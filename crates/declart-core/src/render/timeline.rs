use crate::date::PartialDate;
use crate::model::{Emphasis, Status, TimelineDiagram, TimelineWhen};
use crate::render::status::STATUS_MARKER_R;
use crate::render::{font, status, svg::SvgBuilder, theme::Theme};

const CANVAS_WIDTH_MIN: f32 = 800.0;
const MIN_EVENT_SPACING: f32 = 55.0; // minimum average pixels per event
const TITLE_AREA: f32 = 50.0;
const PADDING_H: f32 = 60.0; // horizontal padding for first/last event
const AXIS_TOP_MIN: f32 = 30.0; // distance from the title to the axis when the labels need less
const TICK_HEIGHT: f32 = 10.0;
const LABEL_GAP: f32 = 6.0; // clearance between a tick, a date row or a label row and the next one
const LABEL_W: f32 = 120.0; // widest line of a milestone's label
const LABEL_CLEARANCE: f32 = 10.0; // horizontal clearance between two labels or dates in a row
const DOT_RADIUS: f32 = 5.0;
const AXIS_LINE_W: f32 = 2.0;
const DATE_FONT_SIZE: f32 = 12.0;
const DATE_ROW_H: f32 = DATE_FONT_SIZE * font::LINE_HEIGHT;

// Period band: bars stacked in lanes below the milestone labels.
const BAND_TOP_GAP: f32 = 20.0; // distance from the milestones below the axis to the first lane
const BAR_HEIGHT: f32 = 22.0;
const LANE_HEIGHT: f32 = 46.0; // bar + its date range + gap
const BAND_BOTTOM_PAD: f32 = 16.0;
const MIN_BAR_WIDTH: f32 = 6.0;
const BAR_TEXT_PAD: f32 = 6.0; // horizontal inset of a label inside its bar
const MIN_INSIDE_LABEL: f32 = 24.0; // narrower bars put their label to the right
const LANE_GAP: f32 = 8.0; // minimum horizontal clearance between items sharing a lane
const STATUS_GAP: f32 = 4.0; // clearance between a label and the status marker beside it
const PRIMARY_DOT_SCALE: f32 = 1.6; // a primary milestone's dot, relative to the normal one

/// A period laid out on the canvas.
struct Bar<'a> {
    x0: f32,
    x1: f32,
    /// Right edge of what is drawn for it, its date range and outside label included.
    right: f32,
    label: &'a str,
    dates: String,
    lane: usize,
    emphasis: Option<Emphasis>,
    status: Option<Status>,
}

pub fn render(diagram: &TimelineDiagram, theme: &Theme) -> String {
    let title_h = if diagram.title.is_some() {
        TITLE_AREA
    } else {
        20.0
    };

    // Expand canvas width when there are many events to reduce label collision
    let n = diagram.events.len();
    let canvas_w = f32::max(
        CANVAS_WIDTH_MIN,
        n as f32 * MIN_EVENT_SPACING + 2.0 * PADDING_H,
    );
    let usable_width = canvas_w - 2.0 * PADDING_H;

    // Events are sorted by start in parse, and every date was validated there.
    let first_day = start_day(diagram.events[0].when.start());
    let last_day = diagram
        .events
        .iter()
        .map(|e| match &e.when {
            TimelineWhen::Point(date) => start_day(date),
            TimelineWhen::Span { end, .. } => parse_date(end).end_day_exclusive(),
        })
        .max()
        .unwrap_or(first_day);
    let day_range = last_day - first_day;
    let x_for = |d: i64| -> f32 {
        if day_range == 0 {
            PADDING_H + usable_width / 2.0
        } else {
            PADDING_H + ((d - first_day) as f32 / day_range as f32) * usable_width
        }
    };

    let points: Vec<(&str, &crate::model::TimelineEvent)> = diagram
        .events
        .iter()
        .filter_map(|e| match &e.when {
            TimelineWhen::Point(date) => Some((date.as_str(), e)),
            TimelineWhen::Span { .. } => None,
        })
        .collect();
    let xs: Vec<f32> = points.iter().map(|(d, _)| x_for(start_day(d))).collect();
    let (labels, rows) = layout_labels(&points, &xs, theme);
    let axis_y = title_h + (TICK_HEIGHT + rows.above()).max(AXIS_TOP_MIN);

    let bars = layout_bars(diagram, theme, &x_for);
    let lanes = bars.iter().map(|b| b.lane + 1).max().unwrap_or(0);
    let below = axis_y + TICK_HEIGHT + rows.below();
    let band_top = below + BAND_TOP_GAP;
    let canvas_h = if lanes == 0 {
        below + BAND_BOTTOM_PAD
    } else {
        band_top + lanes as f32 * LANE_HEIGHT + BAND_BOTTOM_PAD
    };
    // A label at the end of the axis may reach past the padding kept for it.
    let canvas_w = labels
        .iter()
        .map(|l| l.x1)
        .chain(bars.iter().map(|b| b.right))
        .fold(canvas_w, |w, right| w.max(right + LABEL_CLEARANCE));

    let mut builder = SvgBuilder::new(canvas_w, canvas_h);

    if let Some(title) = &diagram.title {
        builder.title(canvas_w / 2.0, TITLE_AREA / 2.0, title, theme);
    }

    // Draw axis line
    builder.line(
        PADDING_H / 2.0,
        axis_y,
        canvas_w - PADDING_H / 2.0,
        axis_y,
        &theme.layers.apex.to_hex(),
        AXIS_LINE_W,
    );

    // Period guides go first so milestones, labels, and bars all sit on top of them.
    draw_guides(&mut builder, &bars, theme, axis_y, band_top);

    // Leaders go first: a label set over one stays readable.
    for (label, &ex) in labels.iter().zip(&xs) {
        if label.row > 0 {
            builder.line(
                ex,
                axis_y - TICK_HEIGHT,
                ex,
                axis_y - TICK_HEIGHT - rows.bottom(label.row) + LABEL_GAP / 2.0,
                &theme.layers.base.to_hex(),
                1.0,
            );
        }
    }

    for (((date, event), label), &ex) in points.iter().zip(&labels).zip(&xs) {
        // Tick mark
        builder.line(
            ex,
            axis_y - TICK_HEIGHT,
            ex,
            axis_y + TICK_HEIGHT,
            &theme.layers.apex.to_hex(),
            1.5,
        );

        // Dot: a primary milestone is larger, a secondary one a lighter tint.
        let (dot_r, dot_color) = match event.emphasis {
            Some(Emphasis::Primary) => (DOT_RADIUS * PRIMARY_DOT_SCALE, theme.layers.apex),
            Some(Emphasis::Secondary) => (
                DOT_RADIUS,
                theme.layers.apex.interpolate(&theme.layers.base, 0.5),
            ),
            None => (DOT_RADIUS, theme.layers.apex),
        };
        builder.circle(ex, axis_y, dot_r, &dot_color.to_hex(), 1.0);

        // A label above the axis stands on its row, one below hangs from it.
        let label_y = if label.above {
            axis_y - TICK_HEIGHT - rows.bottom(label.row) - label.height / 2.0
        } else {
            axis_y + TICK_HEIGHT + rows.dates() + LABEL_GAP + label.height / 2.0
        };
        builder.text_lines(
            label.center,
            label_y,
            &label.lines,
            &theme.title_color.to_hex(),
            label.font_size,
            Some(matches!(event.emphasis, Some(Emphasis::Primary))),
        );
        // Status marker: just right of the label, level with it.
        status::draw_marker_at(
            &mut builder,
            &event.status,
            label.center + label.width / 2.0 + STATUS_GAP + STATUS_MARKER_R,
            label_y,
            theme,
        );

        builder.text(
            ex,
            axis_y + TICK_HEIGHT + (label.date_row as f32 + 0.5) * DATE_ROW_H,
            date,
            &theme.layers.apex.to_hex(),
            DATE_FONT_SIZE,
        );
    }

    draw_bars(&mut builder, &bars, theme, band_top);

    builder.build(theme.backdrop_fill().as_deref())
}

/// A milestone's label and date, placed so that neither overlaps another's.
struct PointLabel {
    lines: Vec<String>,
    font_size: f32,
    width: f32,
    height: f32,
    center: f32,
    /// Horizontal extent, the status marker included.
    x0: f32,
    x1: f32,
    /// Where the milestone is on the axis.
    leader: f32,
    above: bool,
    /// Row above the axis, 0 the nearest. A label below the axis is always in row 0.
    row: usize,
    /// Row below the axis the date stands in, 0 the nearest.
    date_row: usize,
}

/// The heights of the rows milestones take on both sides of the axis.
struct Rows {
    above: Vec<f32>,
    below: f32,
    dates: usize,
}

impl Rows {
    /// Distance from the ticks to the bottom of label row `row` above the axis.
    fn bottom(&self, row: usize) -> f32 {
        LABEL_GAP + self.above[..row].iter().map(|h| h + LABEL_GAP).sum::<f32>()
    }
    fn above(&self) -> f32 {
        self.bottom(self.above.len())
    }
    fn dates(&self) -> f32 {
        self.dates as f32 * DATE_ROW_H
    }
    fn below(&self) -> f32 {
        let labels = if self.below > 0.0 {
            LABEL_GAP + self.below
        } else {
            0.0
        };
        self.dates() + labels
    }
}

/// Places the milestones, from left to right. Labels alternate above and below the axis; one that
/// would run into another takes the other side, then a higher row above the axis, on a leader.
fn layout_labels(
    points: &[(&str, &crate::model::TimelineEvent)],
    xs: &[f32],
    theme: &Theme,
) -> (Vec<PointLabel>, Rows) {
    let mut placed: Vec<PointLabel> = Vec::new();
    let mut rows = Rows {
        above: Vec::new(),
        below: 0.0,
        dates: 0,
    };
    let mut date_ends: Vec<f32> = Vec::new();
    for (i, ((date, event), &x)) in points.iter().zip(xs).enumerate() {
        let (lines, font_size) = font::fit_lines(
            &event.label,
            theme.typography.label_size,
            theme.typography.label_size_min,
            LABEL_W,
            3.0 * theme.typography.label_size * font::LINE_HEIGHT + 0.1,
        );
        let width = lines
            .iter()
            .map(|l| font::measure_text(l, font_size))
            .fold(0.0, f32::max);
        let height = lines.len() as f32 * font_size * font::LINE_HEIGHT;
        let room = marker_room(&event.status);

        // Centred on the milestone, or beside its leader when that is what keeps it clear.
        let centers = [x, x + width / 2.0 + 4.0, x - width / 2.0 - 4.0 - room];
        let is_free = |above: bool, row: usize, center: f32| {
            let (x0, x1) = (center - width / 2.0, center + width / 2.0 + room);
            x0 >= 0.0
                && placed.iter().filter(|p| p.above == above).all(|p| {
                    let apart = x1 + LABEL_CLEARANCE <= p.x0 || p.x1 + LABEL_CLEARANCE <= x0;
                    match p.row.cmp(&row) {
                        std::cmp::Ordering::Equal => apart,
                        // Its leader must not run through a lower label, nor another's through it.
                        std::cmp::Ordering::Less => x < p.x0 - 2.0 || x > p.x1 + 2.0,
                        std::cmp::Ordering::Greater => {
                            let leader = p.leader;
                            leader < x0 - 2.0 || leader > x1 + 2.0
                        }
                    }
                })
        };
        let prefer_above = i % 2 == 0;
        let nearest = [(prefer_above, 0, x), (!prefer_above, 0, x)];
        let higher = (0..=rows.above.len()).flat_map(|row| centers.map(|c| (true, row, c)));
        let (above, row, center) = nearest
            .into_iter()
            .chain(higher)
            .find(|&(above, row, center)| is_free(above, row, center))
            .unwrap_or((true, rows.above.len(), x));

        if above {
            if row == rows.above.len() {
                rows.above.push(0.0);
            }
            rows.above[row] = rows.above[row].max(height);
        } else {
            rows.below = rows.below.max(height);
        }

        let half_date = font::measure_text(date, DATE_FONT_SIZE) / 2.0;
        let date_row = date_ends
            .iter()
            .position(|end| end + LABEL_CLEARANCE <= x - half_date)
            .unwrap_or(date_ends.len());
        if date_row == date_ends.len() {
            date_ends.push(0.0);
        }
        date_ends[date_row] = x + half_date;

        placed.push(PointLabel {
            lines,
            font_size,
            width,
            height,
            center,
            x0: center - width / 2.0,
            x1: center + width / 2.0 + room,
            leader: x,
            above,
            row,
            date_row,
        });
    }
    rows.dates = date_ends.len();
    (placed, rows)
}

fn parse_date(date: &str) -> PartialDate {
    PartialDate::parse(date).expect("timeline dates are validated by parse")
}

fn start_day(date: &str) -> i64 {
    parse_date(date).start_day()
}

/// Shrinks a label toward the theme minimum, then truncates it, to fit `available` px.
fn fit_label(label: &str, theme: &Theme, available: f32) -> (String, f32) {
    let mut fs = theme.typography.label_size;
    let tw = font::measure_text(label, fs);
    if tw > available && available > 0.0 {
        fs = (fs * available / tw).max(theme.typography.label_size_min);
    }
    let display = if font::measure_text(label, fs) > available {
        font::truncate_text(label, fs, available)
    } else {
        label.to_string()
    };
    (display, fs)
}

/// Horizontal room a status marker takes beside a label (zero when no marker is drawn).
fn marker_room(status: &Option<Status>) -> f32 {
    match status {
        Some(Status::Success | Status::Warning | Status::Critical) => {
            2.0 * STATUS_MARKER_R + STATUS_GAP
        }
        Some(Status::Normal) | None => 0.0,
    }
}

/// Whether a bar is wide enough to hold its label (and its status marker); narrower bars put
/// them just to the right.
fn label_inside(bar_w: f32, status: &Option<Status>) -> bool {
    bar_w - 2.0 * BAR_TEXT_PAD - marker_room(status) >= MIN_INSIDE_LABEL
}

/// Positions every period and packs overlapping ones into lanes (first lane that fits).
fn layout_bars<'a>(
    diagram: &'a TimelineDiagram,
    theme: &Theme,
    x_for: &dyn Fn(i64) -> f32,
) -> Vec<Bar<'a>> {
    let mut lane_ends: Vec<f32> = Vec::new();
    let mut bars = Vec::new();
    for event in &diagram.events {
        let TimelineWhen::Span { start, end } = &event.when else {
            continue;
        };
        let x0 = x_for(start_day(start));
        let x1 = f32::max(
            x_for(parse_date(end).end_day_exclusive()),
            x0 + MIN_BAR_WIDTH,
        );
        let dates = format!("{start} – {end}");

        // Horizontal extent the bar claims in its lane: the bar, its centered date range,
        // and an outside label when the bar is too narrow to hold one.
        let center = (x0 + x1) / 2.0;
        let half_dates = font::measure_text(&dates, DATE_FONT_SIZE) / 2.0;
        let left = f32::min(x0, center - half_dates) - LANE_GAP / 2.0;
        let mut right = f32::max(x1, center + half_dates);
        if !label_inside(x1 - x0, &event.status) {
            let outside = x1
                + BAR_TEXT_PAD
                + marker_room(&event.status)
                + font::measure_text(&event.label, theme.typography.label_size);
            right = f32::max(right, outside);
        }
        let lane = match lane_ends.iter().position(|&lane_end| lane_end <= left) {
            Some(lane) => lane,
            None => {
                lane_ends.push(f32::NEG_INFINITY);
                lane_ends.len() - 1
            }
        };
        lane_ends[lane] = right + LANE_GAP / 2.0;
        bars.push(Bar {
            x0,
            x1,
            right,
            label: &event.label,
            dates,
            lane,
            emphasis: event.emphasis.clone(),
            status: event.status.clone(),
        });
    }
    bars
}

/// Faint dashed lines from each period's ends up to the axis, tying the bar to the time scale.
fn draw_guides(builder: &mut SvgBuilder, bars: &[Bar], theme: &Theme, axis_y: f32, band_top: f32) {
    let guide = theme.layers.base.to_hex();
    for bar in bars {
        let top = band_top + bar.lane as f32 * LANE_HEIGHT;
        builder.line_dashed(bar.x0, axis_y, bar.x0, top, &guide, 1.0);
        builder.line_dashed(bar.x1, axis_y, bar.x1, top, &guide, 1.0);
    }
}

fn draw_bars(builder: &mut SvgBuilder, bars: &[Bar], theme: &Theme, band_top: f32) {
    let base_fill = theme.layers.apex.interpolate(&theme.layers.base, 0.35);
    for bar in bars {
        let top = band_top + bar.lane as f32 * LANE_HEIGHT;
        let w = bar.x1 - bar.x0;
        let mid_y = top + BAR_HEIGHT / 2.0;
        let room = marker_room(&bar.status);
        let primary = matches!(bar.emphasis, Some(Emphasis::Primary));

        // Primary: ringed in the background color, like an emphasised box elsewhere.
        // Secondary: a lighter tint.
        let fill = match bar.emphasis {
            Some(Emphasis::Secondary) => base_fill.interpolate(&theme.layers.base, 0.45),
            _ => base_fill,
        };
        let on_fill = theme.text_on(&fill);
        let (stroke, stroke_w) = if primary {
            (theme.background.to_hex(), 3.0)
        } else {
            ("none".to_string(), 0.0)
        };
        builder.rect_rounded(
            bar.x0,
            top,
            w,
            BAR_HEIGHT,
            4,
            &fill.to_hex(),
            &stroke,
            stroke_w,
        );
        if label_inside(w, &bar.status) {
            // The label is centered in the part of the bar the marker leaves free.
            let inner_x1 = bar.x1 - room;
            let (label, fs) = fit_label(bar.label, theme, w - 2.0 * BAR_TEXT_PAD - room);
            builder.text_weighted(
                (bar.x0 + inner_x1) / 2.0,
                mid_y,
                &label,
                &on_fill.to_hex(),
                fs,
                primary,
            );
            status::draw_marker_at(
                builder,
                &bar.status,
                bar.x1 - BAR_TEXT_PAD - STATUS_MARKER_R,
                mid_y,
                theme,
            );
        } else {
            let fs = theme.typography.label_size;
            let lw = font::measure_text(bar.label, fs);
            status::draw_marker_at(
                builder,
                &bar.status,
                bar.x1 + BAR_TEXT_PAD + STATUS_MARKER_R,
                mid_y,
                theme,
            );
            builder.text_weighted(
                bar.x1 + BAR_TEXT_PAD + room + lw / 2.0,
                mid_y,
                bar.label,
                &theme.title_color.to_hex(),
                fs,
                primary,
            );
        }
        builder.text(
            (bar.x0 + bar.x1) / 2.0,
            top + BAR_HEIGHT + DATE_FONT_SIZE,
            &bar.dates,
            &theme.layers.apex.to_hex(),
            DATE_FONT_SIZE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Emphasis, Status, TimelineDiagram, TimelineEvent, TimelineWhen};
    use crate::render::DEFAULT_THEME;

    fn point(date: &str, label: &str) -> TimelineEvent {
        TimelineEvent {
            when: TimelineWhen::Point(date.to_string()),
            label: label.to_string(),
            emphasis: None,
            status: None,
        }
    }

    fn span(start: &str, end: &str, label: &str) -> TimelineEvent {
        TimelineEvent {
            when: TimelineWhen::Span {
                start: start.to_string(),
                end: end.to_string(),
            },
            label: label.to_string(),
            emphasis: None,
            status: None,
        }
    }

    fn make_diagram(title: Option<&str>) -> TimelineDiagram {
        TimelineDiagram {
            title: title.map(String::from),
            events: vec![
                point("2024-01-01", "Start"),
                point("2024-06-01", "Middle"),
                point("2024-12-31", "End"),
            ],
        }
    }

    /// Canvas height from the root `<svg … height="…">` attribute.
    fn svg_height(svg: &str) -> f32 {
        let rest = &svg[svg.find("height=\"").unwrap() + 8..];
        rest[..rest.find('"').unwrap()].parse().unwrap()
    }

    fn rect_count(svg: &str) -> usize {
        svg.matches("<rect x=").count()
    }

    #[test]
    fn render_produces_svg_element() {
        let d = make_diagram(Some("Test"));
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.starts_with("<svg"));
        assert!(svg.ends_with("</svg>"));
    }

    #[test]
    fn render_includes_all_labels() {
        let d = make_diagram(None);
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.contains("Start"));
        assert!(svg.contains("Middle"));
        assert!(svg.contains("End"));
    }

    #[test]
    fn render_includes_dates() {
        let d = make_diagram(None);
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.contains("2024-01-01"));
        assert!(svg.contains("2024-12-31"));
    }

    #[test]
    fn a_milestone_label_wraps_instead_of_being_cut_when_there_is_room() {
        let label = "Budget approved by the board";
        let svg = render(&two_points(point("2024-01-01", label)), &DEFAULT_THEME);
        assert!(!svg.contains('…'));
        assert!(svg.contains("<tspan"));
    }

    #[test]
    fn period_renders_as_bar_with_date_range() {
        let d = TimelineDiagram {
            title: None,
            events: vec![
                point("2024-01-15", "Alpha"),
                span("2024-02", "2024-03", "Beta"),
            ],
        };
        let svg = render(&d, &DEFAULT_THEME);
        assert_eq!(rect_count(&svg), 1, "one bar");
        assert!(svg.contains("Beta"));
        assert!(svg.contains("2024-02 – 2024-03"));
    }

    #[test]
    fn point_only_timeline_has_no_period_band() {
        let svg = render(&make_diagram(None), &DEFAULT_THEME);
        assert_eq!(rect_count(&svg), 0, "no bars");
    }

    #[test]
    fn overlapping_periods_stack_into_lanes() {
        let separate = TimelineDiagram {
            title: None,
            events: vec![
                span("2024-01", "2024-03", "A"),
                span("2024-07", "2024-09", "B"),
            ],
        };
        let overlapping = TimelineDiagram {
            title: None,
            events: vec![
                span("2024-01", "2024-06", "A"),
                span("2024-03", "2024-09", "B"),
            ],
        };
        let one_lane = svg_height(&render(&separate, &DEFAULT_THEME));
        let two_lanes = svg_height(&render(&overlapping, &DEFAULT_THEME));
        assert_eq!(two_lanes - one_lane, LANE_HEIGHT);
    }

    #[test]
    fn axis_range_extends_to_inclusive_period_end() {
        // The only milestone is at the start; the period must still end inside the canvas.
        let d = TimelineDiagram {
            title: None,
            events: vec![
                point("2024-01", "Kickoff"),
                span("2024-01", "2024-12", "Build"),
            ],
        };
        let svg = render(&d, &DEFAULT_THEME);
        let bar = &svg[svg.rfind("<rect x=").unwrap()..];
        let attr = |name: &str| -> f32 {
            let rest = &bar[bar.find(&format!("{name}=\"")).unwrap() + name.len() + 2..];
            rest[..rest.find('"').unwrap()].parse().unwrap()
        };
        let right = attr("x") + attr("width");
        assert!(
            (right - (CANVAS_WIDTH_MIN - PADDING_H)).abs() < 0.5,
            "bar should end at the right edge, got {right}"
        );
    }

    fn with(
        mut e: TimelineEvent,
        emphasis: Option<Emphasis>,
        status: Option<Status>,
    ) -> TimelineEvent {
        e.emphasis = emphasis;
        e.status = status;
        e
    }

    fn two_points(first: TimelineEvent) -> TimelineDiagram {
        TimelineDiagram {
            title: None,
            events: vec![first, point("2024-12-01", "Last")],
        }
    }

    #[test]
    fn a_milestone_status_draws_a_marker_beside_its_label() {
        let critical = DEFAULT_THEME.status.critical.to_hex();
        let plain = render(&two_points(point("2024-01-01", "First")), &DEFAULT_THEME);
        assert!(!plain.contains(&critical), "no status, no marker");
        let marked = render(
            &two_points(with(
                point("2024-01-01", "First"),
                None,
                Some(Status::Critical),
            )),
            &DEFAULT_THEME,
        );
        assert!(marked.contains(&critical));
    }

    #[test]
    fn a_normal_status_draws_no_marker() {
        // NEGATIVE: `normal` is the unmarked baseline.
        let svg = render(
            &two_points(with(
                point("2024-01-01", "First"),
                None,
                Some(Status::Normal),
            )),
            &DEFAULT_THEME,
        );
        let plain = render(&two_points(point("2024-01-01", "First")), &DEFAULT_THEME);
        assert_eq!(svg, plain);
    }

    #[test]
    fn a_period_status_draws_a_marker_and_keeps_its_label() {
        let warning = DEFAULT_THEME.status.warning.to_hex();
        let d = TimelineDiagram {
            title: None,
            events: vec![
                with(
                    span("2024-01", "2024-09", "Build"),
                    None,
                    Some(Status::Warning),
                ),
                point("2024-12-01", "Last"),
            ],
        };
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.contains(&warning));
        assert!(svg.contains(">Build<"));
    }

    #[test]
    fn a_narrow_period_puts_its_marker_and_label_to_the_right() {
        let critical = DEFAULT_THEME.status.critical.to_hex();
        let d = TimelineDiagram {
            title: None,
            events: vec![
                point("2024-01-01", "First"),
                with(
                    span("2024-06-10", "2024-06-12", "Audit"),
                    None,
                    Some(Status::Critical),
                ),
                point("2024-12-31", "Last"),
            ],
        };
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.contains(&critical));
        assert!(svg.contains(">Audit<"));
    }

    #[test]
    fn primary_emphasis_is_bold_and_secondary_is_not() {
        let primary = render(
            &two_points(with(
                point("2024-01-01", "First"),
                Some(Emphasis::Primary),
                None,
            )),
            &DEFAULT_THEME,
        );
        assert!(primary.contains("font-weight=\"bold\""));
        let secondary = render(
            &two_points(with(
                point("2024-01-01", "First"),
                Some(Emphasis::Secondary),
                None,
            )),
            &DEFAULT_THEME,
        );
        assert!(!secondary.contains("font-weight=\"bold\""));
        assert_ne!(
            secondary,
            render(&two_points(point("2024-01-01", "First")), &DEFAULT_THEME),
            "a secondary milestone is tinted"
        );
    }

    #[test]
    fn without_emphasis_or_status_the_picture_is_unchanged() {
        // NEGATIVE: declarations that use neither field draw no marker and nothing bold.
        let svg = render(&make_diagram(Some("T")), &DEFAULT_THEME);
        assert!(!svg.contains("font-weight=\"bold\""));
        assert!(!svg.contains(&DEFAULT_THEME.status.critical.to_hex()));
    }
}
