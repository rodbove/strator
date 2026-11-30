use serde::{Deserialize, Serialize};

pub const PICKUP_SIZE: f32 = 0.4;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "role", rename_all = "snake_case")]
pub enum Role {
    Pickup(Pickup),
    Rival(Rival),
}

impl Role {
    pub fn pickup(&self) -> Option<&Pickup> {
        match self {
            Role::Pickup(pickup) => Some(pickup),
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
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pickup {
    pub item: String,
    pub amount: u32,
}

impl Default for Pickup {
    fn default() -> Self {
        Self {
            item: "Supplies".into(),
            amount: 1,
        }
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
            }),
            Role::Pickup(Pickup {
                item: " ".into(),
                amount: 1,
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
    fn reads_a_role_with_defaults() {
        let role: Role = serde_json::from_str(r#"{"role": "pickup", "item": "Food"}"#).unwrap();
        assert_eq!(
            role,
            Role::Pickup(Pickup {
                item: "Food".into(),
                amount: 1
            })
        );
    }
}
