pub fn default_username() -> String {
    for _ in 1..=20 {
        if let Some(name) = petname::petname(2, "-")
            && name.len() <= 15
        {
            return name;
        }
    }

    return "goofball".to_string();
}
