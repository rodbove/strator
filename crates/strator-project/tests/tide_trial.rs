use std::path::Path;

use strator_project::{Goal, Project, ProjectKind, Role, Scene3d};

#[test]
fn opens_the_tide_trial_example() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/TideTrial");
    let project = Project::open(&root).unwrap();
    assert_eq!(project.kind(), ProjectKind::ThreeD);
    let scene: Scene3d = project.load_scene("Island").unwrap();
    assert!(scene.player().is_some_and(|p| p.character.is_some()));
    let count = |f: fn(&Role) -> bool| {
        scene
            .entities
            .iter()
            .filter(|e| e.role.as_ref().is_some_and(f))
            .count()
    };
    assert_eq!(count(|r| r.rival().is_some()), 3);
    assert_eq!(count(|r| r.trigger().is_some()), 3);
    for goal in &scene.rules.goals {
        if let Goal::Reach { target } = goal {
            assert!(scene.get(*target).is_some());
        }
    }
    let startup = project.load_startup().unwrap();
    assert!(startup.menu.is_some() && startup.win.is_some() && startup.lose.is_some());
    assert_eq!(startup.settings.languages.len(), 2);
}
