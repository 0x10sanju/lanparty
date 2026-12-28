pub const MAX_USERNAME_LEN: usize = 15;
pub fn default_username() -> String {
    for _ in 1..=20 {
        if let Some(name) = petname::petname(2, "-")
            && name.len() <= MAX_USERNAME_LEN
        {
            return name;
        }
    }

    return "goofball".to_string();
}
