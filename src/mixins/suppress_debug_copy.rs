fn suppress_debug_copy(
    game: &mut Game<'_>,
    action: DebugAction,
) -> ::core::ops::ControlFlow<bool> {
    if matches!(
        action,
        DebugAction::CopyLocation | DebugAction::CopyRecreateCommand
    ) && game.player.is_some()
        && !game.reduced_debug_info()
    {
        mod_betterf3c::mark_copy_suppressed();
        return ::core::ops::ControlFlow::Break(true);
    }
    ::core::ops::ControlFlow::Continue(())
}
