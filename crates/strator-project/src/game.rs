use serde::{Deserialize, Serialize};

use crate::Translations;

pub const PICKUP_SIZE: f32 = 0.4;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "role", rename_all = "snake_case")]
pub enum Role {
    Pickup(Pickup),
    Rival(Rival),
    Trigger(Trigger),
}

impl Role {
    pub fn pickup(&self) -> Option<&Pickup> {
        match self {
            Role::Pickup(pickup) => Some(pickup),
            _ => None,
        }
    }

    pub fn trigger(&self) -> Option<&Trigger> {
        match self {
            Role::Trigger(trigger) => Some(trigger),
            _ => None,
        }
    }

    pub fn rival(&self) -> Option<&Rival> {
        match self {
            Role::Rival(rival) => Some(rival),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RivalMove {
    Stand,
    #[default]
    Wander,
    Patrol,
}

impl RivalMove {
    pub const ALL: [RivalMove; 3] = [RivalMove::Stand, RivalMove::Wander, RivalMove::Patrol];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rival {
    pub moves: RivalMove,
    pub speed: f32,
    pub wander: u32,
    pub path: Vec<[i32; 2]>,
    pub chase: bool,
    pub sight: f32,
    pub chase_speed: f32,
    pub damage: u32,
}

impl Default for Rival {
    fn default() -> Self {
        Self {
            moves: RivalMove::Wander,
            speed: 2.0,
            wander: 4,
            path: Vec::new(),
            chase: true,
            sight: 4.0,
            chase_speed: 3.2,
            damage: 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pickup {
    pub item: String,
    pub amount: u32,
    pub heal: u32,
    #[serde(skip_serializing_if = "Message::is_empty")]
    pub message: Message,
}

impl Default for Pickup {
    fn default() -> Self {
        Self {
            item: "Supplies".into(),
            amount: 1,
            heal: 0,
            message: Message::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Message {
    pub speaker: String,
    pub text: String,
    #[serde(skip_serializing_if = "Translations::is_empty")]
    pub translations: Translations,
    pub pause: bool,
}

impl Default for Message {
    fn default() -> Self {
        Self {
            speaker: String::new(),
            text: String::new(),
            translations: Translations::new(),
            pause: true,
        }
    }
}

impl Message {
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }

    pub fn shown(&self, language: Option<&str>) -> &str {
        language
            .and_then(|code| self.translations.get(code))
            .filter(|t| !t.trim().is_empty())
            .unwrap_or(&self.text)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Trigger {
    pub message: Message,
    pub once: bool,
}

impl Default for Trigger {
    fn default() -> Self {
        Self {
            message: Message::default(),
            once: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "goal", rename_all = "snake_case")]
pub enum Goal {
    Collect { item: String, count: u32 },
    Reach { target: u64 },
    Survive { seconds: f32 },
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameRules {
    pub health: u32,
    pub time_limit: f32,
    pub goals: Vec<Goal>,
}

impl GameRules {
    pub fn is_default(&self) -> bool {
        *self == GameRules::default()
    }

    pub fn forget_entity(&mut self, id: u64) {
        self.goals
            .retain(|goal| !matches!(goal, Goal::Reach { target } if *target == id));
    }
}

pub fn item_names<'a>(roles: impl IntoIterator<Item = &'a Role>) -> Vec<String> {
    let mut names: Vec<String> = roles
        .into_iter()
        .filter_map(Role::pickup)
        .map(|p| p.item.trim().to_string())
        .filter(|name| !name.is_empty())
        .collect();
    names.sort();
    names.dedup();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_each_item_once() {
        let roles = [
            Role::Pickup(Pickup::default()),
            Role::Pickup(Pickup {
                item: "Rope ".into(),
                amount: 2,
                ..Pickup::default()
            }),
            Role::Pickup(Pickup {
                item: " ".into(),
                ..Pickup::default()
            }),
            Role::Pickup(Pickup::default()),
        ];
        assert_eq!(item_names(&roles), ["Rope", "Supplies"]);
    }

    #[test]
    fn rivals_are_not_items() {
        let roles = [Role::Rival(Rival::default())];
        assert!(item_names(&roles).is_empty());
        assert!(roles[0].rival().is_some());
        assert!(roles[0].pickup().is_none());
    }

    #[test]
    fn forgets_reach_goals_of_a_deleted_entity() {
        let mut rules = GameRules {
            goals: vec![
                Goal::Reach { target: 4 },
                Goal::Collect {
                    item: "Rope".into(),
                    count: 2,
                },
                Goal::Reach { target: 5 },
            ],
            ..GameRules::default()
        };
        rules.forget_entity(4);
        assert_eq!(rules.goals.len(), 2);
        assert!(!rules.is_default());
        let goal: Goal = serde_json::from_str(r#"{"goal": "survive", "seconds": 60}"#).unwrap();
        assert_eq!(goal, Goal::Survive { seconds: 60.0 });
    }

    #[test]
    fn shows_a_translated_message() {
        let mut message = Message {
            text: "The tide is high".into(),
            ..Message::default()
        };
        message
            .translations
            .insert("pt-BR".into(), "A maré está alta".into());
        message.translations.insert("fr".into(), " ".into());
        assert_eq!(message.shown(Some("pt-BR")), "A maré está alta");
        assert_eq!(message.shown(Some("fr")), "The tide is high");
        assert_eq!(message.shown(None), "The tide is high");
        let role: Role =
            serde_json::from_str(r#"{"role": "trigger", "message": {"text": "Hi"}}"#).unwrap();
        let trigger = role.trigger().unwrap();
        assert!(trigger.once && trigger.message.pause);
        let pickup = serde_json::to_string(&Role::Pickup(Pickup::default())).unwrap();
        assert!(!pickup.contains("message"));
    }

    #[test]
    fn reads_a_role_with_defaults() {
        let role: Role = serde_json::from_str(r#"{"role": "pickup", "item": "Food"}"#).unwrap();
        assert_eq!(
            role,
            Role::Pickup(Pickup {
                item: "Food".into(),
                ..Pickup::default()
            })
        );
    }
}
