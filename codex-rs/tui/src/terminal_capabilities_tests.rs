#![cfg(test)]

use super::images::ImageProtocol;
use super::images::PetImageSupport;
use super::images::PetImageUnsupportedReason;
use super::images::tests::terminal_info_for_test;
use super::kitty_graphics_probe_supported;
use super::live_palette_supported;
use codex_terminal_detection::Multiplexer;
use codex_terminal_detection::TerminalName;
use pretty_assertions::assert_eq;

#[test]
fn live_palette_requires_a_supported_direct_local_terminal() {
    let term = "xterm-256color";
    let tmux = Some(Multiplexer::Tmux { version: None });
    let zellij = Some(Multiplexer::Zellij { version: None });
    for (name, multiplexer, term, ssh, expected) in [
        (TerminalName::Ghostty, None, term, false, true),
        (TerminalName::Rex, None, term, false, true),
        (TerminalName::Kitty, None, term, false, true),
        (TerminalName::Iterm2, None, term, false, false),
        (TerminalName::Unknown, None, term, false, false),
        (TerminalName::Ghostty, None, term, true, false),
        (TerminalName::Ghostty, tmux, term, false, false),
        (TerminalName::Ghostty, zellij, term, false, false),
        (TerminalName::Ghostty, None, "screen-256color", false, false),
        (TerminalName::Ghostty, None, "tmux-256color", false, false),
        (TerminalName::Ghostty, None, "dumb", false, false),
    ] {
        let terminal =
            terminal_info_for_test(name, multiplexer, /*term_program*/ None, Some(term));
        assert_eq!(
            live_palette_supported(&terminal, Some(term), ssh),
            expected,
            "{terminal:?}, ssh={ssh}"
        );
    }
}

#[test]
fn kitty_graphics_probe_runs_only_for_unrecognized_direct_terminals() {
    let term = "xterm-256color";
    let tmux = Some(Multiplexer::Tmux { version: None });
    let zellij = Some(Multiplexer::Zellij { version: None });
    let unsupported = PetImageSupport::Unsupported(PetImageUnsupportedReason::Terminal);
    for (name, multiplexer, term_program, term, detected, expected) in [
        (
            TerminalName::Unknown,
            None,
            Some("HelgeTerminal"),
            term,
            unsupported,
            true,
        ),
        (
            TerminalName::Unknown,
            None,
            Some("contour"),
            term,
            unsupported,
            true,
        ),
        (
            TerminalName::Unknown,
            None,
            Some("rio"),
            term,
            unsupported,
            true,
        ),
        (
            TerminalName::Unknown,
            None,
            Some("herdr"),
            term,
            unsupported,
            true,
        ),
        (TerminalName::Unknown, None, None, term, unsupported, true),
        (
            TerminalName::Unknown,
            None,
            None,
            "foot",
            PetImageSupport::Supported(ImageProtocol::Sixel),
            false,
        ),
        (
            TerminalName::Ghostty,
            None,
            Some("Ghostty"),
            term,
            PetImageSupport::Supported(ImageProtocol::Kitty),
            false,
        ),
        (
            TerminalName::AppleTerminal,
            None,
            Some("Apple_Terminal"),
            term,
            unsupported,
            false,
        ),
        (
            TerminalName::Unknown,
            tmux,
            Some("contour"),
            term,
            unsupported,
            false,
        ),
        (
            TerminalName::Unknown,
            zellij,
            Some("rio"),
            term,
            unsupported,
            false,
        ),
        (
            TerminalName::Unknown,
            None,
            None,
            "screen-256color",
            unsupported,
            false,
        ),
        (
            TerminalName::Unknown,
            None,
            None,
            "tmux-256color",
            unsupported,
            false,
        ),
        (
            TerminalName::Unknown,
            None,
            None,
            "dumb",
            unsupported,
            false,
        ),
    ] {
        let terminal = terminal_info_for_test(name, multiplexer, term_program, Some(term));
        assert_eq!(
            kitty_graphics_probe_supported(&terminal, Some(term), detected),
            expected,
            "{terminal:?}, detected={detected:?}"
        );
    }
}
