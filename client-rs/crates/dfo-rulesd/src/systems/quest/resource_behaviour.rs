//! `src/systems/quest/resourceBehaviour.js`: the law of DFU's QuestResourceBehaviour - what a stood quest person,
//! item or foe does each tick and on a click, read off a view of its state and answered as effects the host applies
//! (show or hide, destroy, cast the queued spells, land the queued items, restrain, injure, kill, count the kill).
//!
//! Kept quirks: the injured check ends the tick (death waits a tick behind injury); the spell gate is exactly zero
//! health; the individual broadcast's answer replaces the direct click's.

use dfo_quest::Quest;

/// The foe the behaviour stands for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FoeView {
    pub hidden: bool,
    pub restrained: bool,
    pub injured_trigger: bool,
    pub death_trigger: bool,
    pub kill_count: f64,
    pub spawn_count: f64,
    /// `None` where the foe has no spell queue.
    pub spell_queue_len: Option<usize>,
    pub item_queue_count: usize,
}

/// The enemy body standing for a foe.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnemyView {
    pub current_health: f64,
    pub max_health: f64,
    pub has_effect_manager: bool,
    pub has_corpse: bool,
}

/// What a tick reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateView {
    pub destroyed: bool,
    pub shelved: bool,
    pub quest_complete: bool,
    /// The machine no longer holds the quest.
    pub quest_gone: bool,
    pub individual_home: bool,
    pub questor_host: bool,
    /// The target resource is a questor.
    pub is_questor: bool,
    /// The target is a Person: (hidden, destroyed).
    pub person: Option<(bool, bool)>,
    pub enemy: Option<EnemyView>,
    /// The target Foe (with an enemy body); `None` where the target is gone.
    pub foe: Option<FoeView>,
}

/// The behaviour's own saved state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BehaviourState {
    pub is_foe_dead: bool,
    pub spell_pos: usize,
    pub item_pos: usize,
    /// Not saved: a restrained foe restrains again after a load.
    pub restraint_applied: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// This object shown or hidden.
    SetActive(bool),
    /// The person's own behaviour hides its object (a hidden or destroyed Person).
    PersonOff,
    /// Unmount the object (and the component goes with it).
    Destroy,
    /// Hand the queued spells `from..to` to the body.
    CastSpells(usize, usize),
    /// Land the foe's cloned item queue on the corpse (true) or the living body.
    AddItems { corpse: bool },
    SetNonHostile,
    SetInjured,
    ZeroHealth,
    IncrementKills,
}

/// `update`: one tick, in DFU's order; `state` moves as the JS's fields do.
pub fn update(v: &UpdateView, state: &mut BehaviourState) -> Vec<Effect> {
    let mut out = Vec::new();
    if v.destroyed {
        return out;
    }
    let enemy = v.enemy.as_ref();
    if v.shelved && enemy.is_none() {
        if !v.individual_home {
            out.push(Effect::SetActive(v.is_questor));
        }
        return out;
    }
    if v.quest_complete && enemy.is_none() {
        if !v.individual_home && !v.is_questor {
            out.push(Effect::SetActive(false));
        }
        return out;
    }
    if v.quest_gone && enemy.is_none() {
        if !v.individual_home && !v.questor_host {
            out.push(Effect::SetActive(false));
        }
        return out;
    }
    if v.person.is_some_and(|(hidden, destroyed)| hidden || destroyed) {
        out.push(Effect::PersonOff);
    }
    let Some(e) = enemy else { return out };
    let Some(foe) = &v.foe else { return out };
    if foe.hidden {
        out.push(Effect::Destroy);
        return out;
    }
    if let Some(len) = foe.spell_queue_len {
        if state.spell_pos != len && e.current_health != 0.0 && e.has_effect_manager {
            out.push(Effect::CastSpells(state.spell_pos, len));
            state.spell_pos = len;
        }
    }
    if foe.item_queue_count != 0 && state.item_pos != foe.item_queue_count {
        out.push(Effect::AddItems { corpse: e.has_corpse });
        state.item_pos = foe.item_queue_count;
    }
    if foe.restrained && !state.restraint_applied {
        out.push(Effect::SetNonHostile);
        state.restraint_applied = true;
    }
    if e.current_health < e.max_health && !foe.injured_trigger {
        out.push(Effect::SetInjured);
        return out;
    }
    if state.is_foe_dead && e.current_health > 0.0 && foe.kill_count < foe.spawn_count {
        state.is_foe_dead = false;
    }
    let mut health = e.current_health;
    if !state.is_foe_dead && foe.death_trigger {
        out.push(Effect::ZeroHealth);
        health = 0.0;
    }
    if health <= 0.0 && !state.is_foe_dead {
        out.push(Effect::IncrementKills);
        state.is_foe_dead = true;
    }
    out
}

/// What a click reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClickView {
    pub destroyed: bool,
    pub has_target: bool,
    pub shelved: bool,
    pub quest_complete: bool,
    pub is_item: bool,
    /// The peer StaticNPC's faction, where it is an individual NPC's.
    pub individual_faction: Option<i32>,
}

/// What a click does: click the resource (an item also goes to the player and hides), and the individual broadcast.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Click {
    pub click_resource: bool,
    pub transfer_item: bool,
    /// Click every running quest's individual Persons of this faction; its answer replaces `found`.
    pub broadcast: Option<i32>,
    pub found: bool,
}

/// `doClick`.
pub fn do_click(v: &ClickView) -> Click {
    if v.destroyed {
        return Click::default();
    }
    let direct = v.has_target && !v.shelved && !v.quest_complete;
    Click {
        click_resource: direct,
        transfer_item: direct && v.is_item,
        broadcast: v.individual_faction,
        found: direct,
    }
}

/// `clickAllIndividualNPCs`: (quest index, resource index) of every running quest's individual Person of the
/// faction; the click's answer is whether there is one.
pub fn individual_npcs_of(quests: &[&Quest], faction_id: i32) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (qi, q) in quests.iter().enumerate() {
        if q.complete || q.tombstoned || q.shelved_at.is_some() {
            continue;
        }
        for (ri, r) in q.resources.iter().enumerate() {
            if r.person().is_some_and(|p| p.is_individual && p.faction_id == Some(faction_id)) {
                out.push((qi, ri));
            }
        }
    }
    out
}
