fn suppress_debug_crash(game: &mut Game<'_>) -> ::core::ops::ControlFlow<Result<()>> {
    if game.debug_keys.modifier_down && game.debug_keys.crash_key_time > 0 {
        return ::core::ops::ControlFlow::Break(Ok(()));
    }
    ::core::ops::ControlFlow::Continue(())
}
