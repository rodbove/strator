use crate::ProjectError;
use crate::error::invalid;

pub fn validate_name(name: &str) -> Result<&str, ProjectError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(invalid("name is empty"));
    }
    if name.len() > 64 {
        return Err(invalid("name is longer than 64 characters"));
    }
    if name.starts_with('.') {
        return Err(invalid("name cannot start with a dot"));
    }
    let allowed = |c: char| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.');
    if !name.chars().all(allowed) {
        return Err(invalid(
            "use only letters, digits, spaces, dots, '-' and '_'",
        ));
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_valid_names() {
        assert_eq!(validate_name("  Level 1 ").unwrap(), "Level 1");
    }

    #[test]
    fn rejects_empty_names() {
        assert!(validate_name("   ").is_err());
    }

    #[test]
    fn rejects_path_separators() {
        assert!(validate_name("a/b").is_err());
        assert!(validate_name("a\\b").is_err());
    }

    #[test]
    fn rejects_hidden_names() {
        assert!(validate_name("..").is_err());
        assert!(validate_name(".git").is_err());
    }
}
