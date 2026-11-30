//! `patterns::colors::palette` holds the crossterm palette as revue colors
//! (#826)

use crossterm::style::Color as Crossterm;
use revue::patterns::colors::{self, palette};
use revue::style::Color;

fn same(crossterm: Crossterm, revue: Color, name: &str) {
    match crossterm {
        Crossterm::Rgb { r, g, b } => assert_eq!(revue, Color::rgb(r, g, b), "{name}"),
        other => panic!("{name}: {other:?}"),
    }
}

#[test]
fn every_palette_color_matches_its_crossterm_twin() {
    let pairs = [
        (colors::CYAN, palette::CYAN, "CYAN"),
        (colors::GREEN, palette::GREEN, "GREEN"),
        (colors::YELLOW, palette::YELLOW, "YELLOW"),
        (colors::RED, palette::RED, "RED"),
        (colors::BLUE, palette::BLUE, "BLUE"),
        (colors::PURPLE, palette::PURPLE, "PURPLE"),
        (colors::ORANGE, palette::ORANGE, "ORANGE"),
        (colors::FG, palette::FG, "FG"),
        (colors::FG_DIM, palette::FG_DIM, "FG_DIM"),
        (colors::FG_SUBTLE, palette::FG_SUBTLE, "FG_SUBTLE"),
        (colors::BG, palette::BG, "BG"),
        (colors::BG_SUBTLE, palette::BG_SUBTLE, "BG_SUBTLE"),
        (colors::BG_INSET, palette::BG_INSET, "BG_INSET"),
        (colors::BORDER, palette::BORDER, "BORDER"),
        (colors::BORDER_MUTED, palette::BORDER_MUTED, "BORDER_MUTED"),
        (colors::SUCCESS, palette::SUCCESS, "SUCCESS"),
        (colors::ERROR, palette::ERROR, "ERROR"),
        (colors::WARNING, palette::WARNING, "WARNING"),
        (colors::INFO, palette::INFO, "INFO"),
    ];
    for (crossterm, revue, name) in pairs {
        same(crossterm, revue, name);
    }
}

#[test]
fn palette_helpers_match_their_crossterm_twins() {
    for success in [false, true] {
        same(
            colors::status_color(success),
            palette::status_color(success),
            "status",
        );
        for building in [false, true] {
            same(
                colors::build_color(building, success),
                palette::build_color(building, success),
                "build",
            );
        }
    }
    for level in [0, 1, 2, 3, 4, 5, u8::MAX] {
        same(
            colors::priority_color(level),
            palette::priority_color(level),
            "priority",
        );
    }
}
