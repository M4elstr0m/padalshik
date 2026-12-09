# 0015: A live, resizable report and a scan progress view

Status: accepted (2026-12-05, user decision). Amends the "no screen loop, not
interactive" rule from `INITIAL_PROMPT.md` and `CLAUDE.md` for this one view.

## Decision

- During a scan, an inline Ratatui view (`report::busy`) shows a small
  animated shield (`report::pixelart`) and the live CVE count, reading a
  `Progress` (`src/progress.rs`) that `intel::scan` updates. A terminal only;
  `--json` or a pipe runs exactly as before, no thread, no animation.
- After the scan, the report (`report::live`) stays open: a real terminal
  screen, not the alternate screen, that redraws on resize and scrolls with
  arrow keys, until `q`, `Esc` or Ctrl+C. What is on screen when it quits
  stays in the terminal's normal history, "just over the cursor" per the
  user's own words, since it was never swapped to the alternate buffer.
- Both views open with `Clear(ClearType::Purge)` then `Terminal::clear()`,
  and the live view repeats `Terminal::clear()` on every `Event::Resize`.

## Reason

The user asked for this directly, after the original non-interactive rule
was explained back to them. "Interactive" here is read-only within itself:
it takes keys to scroll and quit, nothing else; no confirmation, no input is
sent anywhere.

## Found while verifying (not from a screenshot: a pty harness with a tiny
## hand-rolled ANSI-to-grid renderer, so the finding is about the real binary)

- Without the `Purge` clear, old terminal content (the shell prompt, the busy
  view's last frame) showed through any cell the live frame left blank,
  since Ratatui only diffs against its own previous frame, which starts
  empty. Confirmed in a real screenshot sent by the user, then reproduced
  and fixed under the pty harness.
- Ratatui only re-clears on its own for a *width* shrink; a resize that only
  changes height, or that grows, could leave a stale fragment behind. Fixed
  by clearing on every `Event::Resize`, not relying on that heuristic.
- The findings table was built once for the full, wide column set; at a
  narrower width than `findings::NARROWEST_WITH_SUMMARY` it overlapped
  itself. Fixed by recomputing the dropped-summary-column cutoff every
  frame, the same threshold the static report already uses.

## Rejected

- The alternate screen: the user explicitly wants the content to remain
  after quitting, which the alternate screen is designed to undo.
- A GUI (Xvfb and a terminal emulator) screenshot as the verification method: unreliable in
  this sandbox and, more importantly, no more trustworthy than reading the
  real bytes the binary writes. The pty harness replays those bytes exactly.

## Limits

No mouse support. Scrolling is a plain offset, not a selection highlight.
