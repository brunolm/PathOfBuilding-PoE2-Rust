//! Which weapon sets each socket group works in (`CacheSocketGroupWeaponSetValidity`,
//! `ReconcileSocketGroupWeaponSets`, `IsSocketGroupWeaponSetValid`): after a calculation,
//! groups whose skill is disabled in a set are moved out of it, and skills that reserve
//! Spirit in every set are forced into all of them.

use std::collections::HashMap;
use std::rc::Rc;

use anyhow::Result;
use pob_calc::calcs::{build_output, wipe_global_cache};
use pob_calc::model::{CalcBuild, Env, GroupRef, Mode, Override, SocketGroup};
use pob_calc::setup::init_env;

use crate::guarded;

type GroupKey = *const std::cell::RefCell<SocketGroup>;

/// The groups to validate in every set before reconciling (`validateSocketGroup`).
#[derive(Clone, Default)]
pub enum Validate {
    #[default]
    None,
    All,
    Group(GroupRef),
}

impl Validate {
    fn covers(&self, group: &GroupRef) -> bool {
        match self {
            Validate::None => false,
            Validate::All => true,
            Validate::Group(g) => Rc::ptr_eq(g, group),
        }
    }
}

/// `weaponSetValidityCache`: per group, whether its selected skill works in sets 1 to 3.
#[derive(Default)]
pub struct WeaponSetValidity {
    revision: Option<u64>,
    cache: HashMap<GroupKey, [Option<bool>; 3]>,
}

impl WeaponSetValidity {
    /// `CalcsTab:BuildOutput(validateWeaponSets)`: the main calculation, redone when moving
    /// socket groups to the weapon sets their skills work in changed any. The flag is
    /// whether a group moved.
    pub fn build_main_output(&mut self, calc: &Rc<CalcBuild>, revision: u64, validate: &Validate) -> Result<(Rc<Env>, bool)> {
        wipe_global_cache();
        let env = guarded(|| build_output(calc, Mode::Main))?;
        if !self.reconcile(calc, &env, revision, validate) {
            return Ok((env, false));
        }
        wipe_global_cache();
        let env = guarded(|| build_output(calc, Mode::Main))?;
        self.cache_env(calc, Some(&env), revision);
        Ok((env, true))
    }

    /// `ReconcileSocketGroupWeaponSets(env, validateSocketGroup)` for the calculation of
    /// `revision`. True when a group's sets changed.
    pub fn reconcile(&mut self, calc: &Rc<CalcBuild>, env: &Env, revision: u64, validate: &Validate) -> bool {
        self.cache_env(calc, Some(env), revision);
        let count = weapon_set_count(calc, env);
        let mut changed = false;
        for group_ref in calc.socket_groups() {
            let (enabled, locked, forced_both) = {
                let group = group_ref.borrow();
                (group.enabled, is_locked(calc, &group), group.forced_both)
            };
            if !enabled || locked {
                continue;
            }
            if forced_both {
                let mut group = group_ref.borrow_mut();
                for enabled in group_sets_mut(&mut group).into_iter().take(usize::from(count)) {
                    changed |= !*enabled;
                    *enabled = true;
                }
                continue;
            }
            let key = Rc::as_ptr(&group_ref);
            let current = usize::from(env.weapon_set.get());
            let invalid_in_current = self.cache.get(&key).is_some_and(|v| current.checked_sub(1).and_then(|i| v.get(i)) == Some(&Some(false)));
            if validate.covers(&group_ref) || invalid_in_current {
                for set in 1..=count {
                    self.is_valid(calc, env, revision, &group_ref, set);
                }
            }
            if let Some(validity) = self.cache.get(&key).copied().and_then(|v| known_validity(&v, count)) {
                changed |= apply_validity(&mut group_ref.borrow_mut(), &validity);
            }
        }
        changed
    }

    /// Whether the group (and so the display group of the Skills tab) still needs its sets
    /// validated for this calculation.
    pub fn needs_reconcile(&self, calc: &CalcBuild, env: &Env, group: &GroupRef, revision: u64) -> bool {
        if self.revision != Some(revision) {
            return true;
        }
        let g = group.borrow();
        if !g.enabled || is_locked(calc, &g) || g.forced_both {
            return false;
        }
        let count = weapon_set_count(calc, env);
        !self.cache.get(&Rc::as_ptr(group)).is_some_and(|v| known_validity(v, count).is_some())
    }

    /// The cached validity of the group in sets 1 to 3.
    pub fn cached(&self, group: &GroupRef) -> [Option<bool>; 3] {
        self.cache.get(&Rc::as_ptr(group)).copied().unwrap_or_default()
    }

    /// Whether nothing has been cached since the last calculation started.
    pub fn is_empty(&self) -> bool {
        self.revision.is_none() && self.cache.is_empty()
    }

    /// `CacheSocketGroupWeaponSetValidity(env)`: a new calculation starts a new cache, then
    /// the environment's and its weapon set contexts' selected skills are recorded.
    pub fn cache_env(&mut self, calc: &CalcBuild, env: Option<&Env>, revision: u64) {
        if self.revision != Some(revision) {
            self.revision = Some(revision);
            self.cache.clear();
            for group in calc.socket_groups() {
                group.borrow_mut().forced_both = false;
            }
        }
        let Some(env) = env else { return };
        self.cache_context(env);
        let contexts: Vec<Rc<Env>> = env.weapon_set_envs.borrow().as_ref().map(|m| m.values().cloned().collect()).unwrap_or_default();
        for context in contexts {
            self.cache_context(&context);
        }
    }

    /// `cacheWeaponSetContext`.
    fn cache_context(&mut self, env: &Env) {
        let skills = env.weapon_set_validation_skill_list.borrow().clone().unwrap_or_else(|| env.player.active_skills());
        let calcs = env.mode == Mode::Calcs;
        let mut seen: HashMap<GroupKey, f64> = HashMap::new();
        for skill in skills {
            let Some(group_ref) = &skill.socket_group else { continue };
            if skill.skill_data.borrow().get("reservesInAllWeaponSets").is_some_and(pob_core::Value::truthy) {
                group_ref.borrow_mut().forced_both = true;
            }
            let key = Rc::as_ptr(group_ref);
            let count = seen.entry(key).or_insert(0.0);
            *count += 1.0;
            let selected = {
                let group = group_ref.borrow();
                if calcs { group.main_active_skill_calcs } else { group.main_active_skill }
            };
            if *count != selected.unwrap_or(1.0) {
                continue;
            }
            let effect = &skill.active_effect;
            let stat_set = if calcs && effect.stat_set_calcs.borrow().is_some() { effect.stat_set_for(true) } else { effect.stat_set_for(false) };
            let disabled = stat_set.as_ref().is_some_and(|s| s.skill_flags.borrow().has("disable"));
            let set = usize::from(env.weapon_set.get()).clamp(1, 3) - 1;
            self.cache.entry(key).or_default()[set] = Some(!disabled);
        }
    }

    /// `IsSocketGroupWeaponSetValid`: calculates the group as the main skill in the set
    /// when the cache has no answer.
    pub fn is_valid(&mut self, calc: &Rc<CalcBuild>, main_env: &Env, revision: u64, group: &GroupRef, set: u8) -> bool {
        self.cache_env(calc, Some(main_env), revision);
        let key = Rc::as_ptr(group);
        let slot = usize::from(set) - 1;
        if let Some(valid) = self.cache.entry(key).or_default()[slot] {
            return valid;
        }
        let Some(index) = calc.skills_tab.borrow().index_of(group) else { return true };
        let over = Override { weapon_set: Some(set), main_socket_group: Some(index), skip_weapon_set_contexts: true, ..Default::default() };
        let mut valid = true;
        match guarded(|| init_env(calc, Mode::Calculator, over, None).env) {
            Ok(env) if env.player.main_skill().is_some() => {
                self.cache_env(calc, Some(&env), revision);
                valid = self.cache.get(&key).and_then(|v| v[slot]) != Some(false);
            }
            Ok(_) => {}
            Err(e) => eprintln!("Error validating weapon set {set} for socket group {index}: {e}"),
        }
        self.cache.entry(key).or_default()[slot] = Some(valid);
        valid
    }
}

/// `IsSocketGroupWeaponSetLocked`: skills granted by a weapon slot's item.
pub fn is_locked(calc: &CalcBuild, group: &SocketGroup) -> bool {
    (group.source_item.is_some() || group.source.as_deref() == Some("Default Attack"))
        && group.slot.as_deref().and_then(|s| calc.items_tab.slot(s)).is_some_and(|s| s.weapon_set.is_some())
}

/// `itemsTab:GetWeaponSetCount()`: the sets the main calculation makes available.
pub fn weapon_set_count(calc: &CalcBuild, env: &Env) -> u8 {
    calc.items_tab.weapon_set_count(Some(&env.mod_db))
}

/// `HasWeaponSetValidity`: the validity of every available set, once all are known.
fn known_validity(validity: &[Option<bool>; 3], count: u8) -> Option<Vec<bool>> {
    validity.iter().take(usize::from(count)).copied().collect()
}

fn group_sets_mut(group: &mut SocketGroup) -> [&mut bool; 3] {
    [&mut group.set1, &mut group.set2, &mut group.set3]
}

/// `ApplySocketGroupWeaponSetValidity`: disables the sets the group cannot be used in.
/// Valid sets keep their state, unless that would leave none enabled; a group valid in
/// none goes in all of them. `validity` covers the available sets.
pub fn apply_validity(group: &mut SocketGroup, validity: &[bool]) -> bool {
    let sets = group_sets_mut(group);
    let any_valid = validity.contains(&true);
    let any_valid_enabled = validity.iter().zip(&sets).any(|(valid, enabled)| *valid && **enabled);
    let mut changed = false;
    for (valid, enabled) in validity.iter().zip(sets) {
        let state = !any_valid || (*valid && (*enabled || !any_valid_enabled));
        changed |= *enabled != state;
        *enabled = state;
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(set1: bool, set2: bool, set3: bool) -> SocketGroup {
        SocketGroup { set1, set2, set3, enabled: true, ..Default::default() }
    }

    fn sets(g: &SocketGroup) -> [bool; 3] {
        [g.set1, g.set2, g.set3]
    }

    #[test]
    fn validity_moves_groups_between_sets() {
        let mut g = group(true, true, true);
        assert!(apply_validity(&mut g, &[false, true]));
        assert_eq!(sets(&g), [false, true, true], "set 3 is untouched while unavailable");
        assert!(!apply_validity(&mut g, &[true, true]), "valid in both keeps the choice");
        assert!(apply_validity(&mut g, &[false, false]));
        assert_eq!(sets(&g), [true, true, true], "valid in neither goes in both");
        let mut none = group(false, false, false);
        assert!(apply_validity(&mut none, &[true, true]));
        assert_eq!(sets(&none)[..2], [true, true]);
    }

    #[test]
    fn validity_with_three_sets() {
        let mut g = group(true, true, true);
        assert!(apply_validity(&mut g, &[false, false, true]));
        assert_eq!(sets(&g), [false, false, true]);
        let mut g = group(true, false, false);
        assert!(apply_validity(&mut g, &[false, true, true]));
        assert_eq!(sets(&g), [false, true, true], "an enabled valid set is kept, else every valid set");
    }
}
