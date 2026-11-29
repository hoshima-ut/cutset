//! The panel marks of the panel rail, on the same 16×16 grid as the other icons. Each is our own
//! drawing of what the panel holds, distinct at a glance from the rest of the rail.

use super::{Icon, Pen16};

/// Draw `icon` with `pen`; nothing when it is not a panel mark.
pub(super) fn paint(pen: &Pen16<'_>, icon: Icon) {
    match icon {
        Icon::BrowseMedia => {
            // a folder and a lens over its corner
            pen.line(&[(7.5, 12.5), (1.5, 12.5), (1.5, 3.5), (5.5, 3.5), (7.0, 5.0), (12.5, 5.0), (12.5, 7.5)]);
            pen.circle(11.0, 11.0, 2.6);
            pen.line(&[(12.9, 12.9), (14.8, 14.8)]);
        }
        Icon::History => {
            // a clock face whose rim runs back to an arrow
            pen.arc(8.0, 8.5, 5.5, 200.0, 520.0);
            pen.fill(&[(1.0, 6.0), (4.8, 5.4), (2.4, 9.0)]);
            pen.line(&[(8.0, 5.5), (8.0, 8.5), (10.5, 10.0)]);
        }
        Icon::Tag => {
            // a label tag with its hole
            pen.closed(&[(2.0, 2.0), (8.5, 2.0), (14.0, 7.5), (8.0, 13.5), (2.0, 7.5)]);
            pen.circle(5.5, 5.5, 1.3);
        }
        Icon::ClipMixer => {
            // one clip's waveform over a fader
            pen.rect(1.5, 2.5, 14.5, 8.0);
            pen.line(&[(3.5, 5.25), (5.0, 3.8), (6.5, 6.7), (8.0, 4.2), (9.5, 6.3), (11.0, 4.6), (12.5, 5.25)]);
            pen.line(&[(1.5, 12.0), (14.5, 12.0)]);
            pen.rect_fill(9.0, 10.0, 11.5, 14.0);
        }
        Icon::TrackMixer => {
            // three channel faders at different levels
            for (x, y) in [(3.5, 9.0), (8.0, 5.0), (12.5, 10.5)] {
                pen.line(&[(x, 2.0), (x, 14.0)]);
                pen.rect_fill(x - 1.8, y - 1.2, x + 1.8, y + 1.2);
            }
        }
        Icon::Graphics => {
            // a title letter over a shape
            pen.line(&[(1.5, 2.5), (9.5, 2.5)]);
            pen.line(&[(5.5, 2.5), (5.5, 10.5)]);
            pen.rect(8.0, 7.5, 14.5, 14.0);
        }
        Icon::SoundBars => {
            // a level shape of five bars around the middle
            for (x, h) in [(2.5, 2.0), (5.25, 4.5), (8.0, 6.0), (10.75, 3.5), (13.5, 1.5)] {
                pen.line(&[(x, 8.0 - h), (x, 8.0 + h)]);
            }
        }
        Icon::ColorWheel => {
            // a colour wheel with its puck off the centre
            pen.circle(8.0, 8.0, 6.0);
            pen.dot(8.0, 8.0, 0.7);
            pen.circle(10.4, 5.6, 1.6);
        }
        Icon::Scope => {
            // a graticule with a trace across it
            pen.rect(1.5, 2.5, 14.5, 13.5);
            pen.line(&[(1.5, 8.0), (3.0, 8.0)]);
            pen.line(&[(13.0, 8.0), (14.5, 8.0)]);
            pen.line(&[(3.5, 11.0), (5.5, 6.0), (7.5, 9.5), (9.5, 4.5), (11.0, 8.5), (12.5, 6.5)]);
        }
        _ => {}
    }
}
