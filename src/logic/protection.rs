//! Whether a player may change a spawner, from what the server and the protection plugins say.

/// The answer about a spawner.
#[derive(Debug, PartialEq, Eq)]
pub enum Access<E> {
    /// Nothing protects it.
    Granted,
    /// The spawn protection or a plugin keeps the player from it.
    Protected,
    /// A question could not be answered, so the spawner stays as it is.
    Unknown(E),
}

/// Asks the spawn protection first and the protection plugins only if it lets the player
/// through.
pub fn access<E>(
    spawn_protected: Result<bool, E>,
    plugins_allow: impl FnOnce() -> Result<bool, E>,
) -> Access<E> {
    let allowed = match spawn_protected {
        Ok(true) => return Access::Protected,
        Ok(false) => plugins_allow(),
        Err(why) => return Access::Unknown(why),
    };
    match allowed {
        Ok(true) => Access::Granted,
        Ok(false) => Access::Protected,
        Err(why) => Access::Unknown(why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_without_an_answer_never_grants() {
        assert_eq!(access(Ok(false), || Err("down")), Access::Unknown("down"));
        assert_eq!(access(Err("down"), || Ok(true)), Access::Unknown("down"));
    }

    #[test]
    fn both_protections_must_let_the_player_through() {
        assert_eq!(access::<()>(Ok(false), || Ok(true)), Access::Granted);
        assert_eq!(access::<()>(Ok(false), || Ok(false)), Access::Protected);
        assert_eq!(
            access::<()>(Ok(true), || unreachable!("not asked")),
            Access::Protected
        );
    }
}
