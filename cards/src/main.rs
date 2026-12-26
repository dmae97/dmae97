//! Draws the profile's SVG cards from one GitHub GraphQL response.
//!
//! gh api graphql -f login=<user> -F query=@query.graphql > data.json
//! cargo run --release -- data.json <out-dir>

use serde_json::Value;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::{env, error::Error, fs, path::Path};

const SERIF: &str = "Newsreader,'Iowan Old Style',Georgia,'Times New Roman',serif";
const MONO: &str = "'JetBrains Mono',ui-monospace,SFMono-Regular,Menlo,Consolas,monospace";

/// Repositories that get a card, with the text shown on it.
const SYSTEMS: [(&str, &str, [&str; 2]); 4] = [
    ("omk", "OMK", ["CLI harness for coding agents: OS sandbox,", "locked test gates, git worktree isolation."]),
    ("Adaptorch-MCP", "AdaptOrch MCP", ["MCP server, CLI and Python SDK for DAG", "routing and execution receipts."]),
    ("omk-crawling", "omk-crawling", ["One router over four crawling backends,", "escalating until the page is readable."]),
    ("roblox-studio-mcp-server-updated", "Roblox Studio MCP", ["Model Context Protocol server that lets", "an agent work inside Roblox Studio."]),
];

struct Theme {
    name: &'static str,
    paper: &'static str,
    ink: &'static str,
    mute: &'static str,
    rule: &'static str,
    grid: &'static str,
    red: &'static str,
    /// Contribution ramp: empty, then low to high.
    ramp: [&'static str; 5],
    languages: [&'static str; 6],
}

const THEMES: [Theme; 2] = [
    Theme {
        name: "light",
        paper: "#ede5d5",
        ink: "#161616",
        mute: "#6a6457",
        rule: "#161616",
        grid: "#e5dccb",
        red: "#b8261f",
        ramp: ["#ddd3bf", "#d3b57a", "#b8924a", "#c4553f", "#b8261f"],
        languages: ["#b8261f", "#1c1c1c", "#b8924a", "#6a6457", "#c98a72", "#a99f8b"],
    },
    Theme {
        name: "dark",
        paper: "#161615",
        ink: "#f3ecdd",
        mute: "#a49b88",
        rule: "#57524a",
        grid: "#1f1f1d",
        red: "#e2574c",
        ramp: ["#2b2a27", "#6b5530", "#b8924a", "#c9543f", "#ee6a5c"],
        languages: ["#e2574c", "#f3ecdd", "#b8924a", "#8b8372", "#a4604e", "#57524a"],
    },
];

struct Day {
    date: String,
    weekday: usize,
    count: u64,
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Scale a #rrggbb colour towards black, for the shaded faces of a bar.
fn shade(hex: &str, k: f64) -> String {
    let channel = |i: usize| (u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0) as f64 * k) as u8;
    format!("#{:02x}{:02x}{:02x}", channel(1), channel(3), channel(5))
}

/// Current and longest run of days with a contribution. A quiet last day does
/// not end the current run, because that day is not over yet.
fn streaks(counts: &[u64]) -> (usize, usize) {
    let longest = counts.split(|&c| c == 0).map(<[u64]>::len).max().unwrap_or(0);
    let closed = match counts.split_last() {
        Some((0, rest)) => rest,
        _ => counts,
    };
    (closed.iter().rev().take_while(|&&c| c > 0).count(), longest)
}

fn frame(t: &Theme, w: u32, h: u32, label: &str, css: &str, body: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img" aria-label="{label}">
<style>.m{{font:500 13px {MONO};letter-spacing:.06em;fill:{mute}}}.r{{fill:{red}}}.i{{fill:{ink}}}.s{{font-family:{SERIF};fill:{ink};letter-spacing:-.02em}}{css}@media (prefers-reduced-motion:reduce){{*{{animation:none!important}}.motion{{display:none}}}}</style>
<defs><pattern id="g" width="40" height="40" patternUnits="userSpaceOnUse"><path d="M40 0H0V40" fill="none" stroke="{grid}"/></pattern></defs>
<rect width="{w}" height="{h}" fill="{paper}"/><rect width="{w}" height="{h}" fill="url(#g)"/>
{body}</svg>
"##,
        label = escape(label),
        mute = t.mute,
        red = t.red,
        ink = t.ink,
        grid = t.grid,
        paper = t.paper,
    )
}

fn header(t: &Theme, w: u32, left: &str, right: &str) -> String {
    format!(
        r#"<text class="m i" x="32" y="40">{left}</text><text class="m r" x="{x}" y="40" text-anchor="end">{right}</text><path d="M32 56H{x}" stroke="{rule}"/>
"#,
        x = w - 32,
        rule = t.rule,
    )
}

fn skyline(t: &Theme, weeks: &[Vec<Day>], total: u64) -> String {
    const WEEK: (f64, f64) = (15.6, 3.1);
    const DAY: (f64, f64) = (-9.0, 7.6);
    const GAP: f64 = 0.84;
    let peak = weeks.iter().flatten().max_by_key(|d| d.count);
    let max = peak.map_or(1, |d| d.count).max(1);
    let mut body = header(t, 1000, "CONTRIBUTIONS, LAST 12 MONTHS", "FIG. III · SKYLINE");
    for (w, week) in weeks.iter().enumerate() {
        let _ = write!(body, r#"<g class="w" style="animation-delay:{}ms">"#, w * 28);
        for day in week {
            let (wf, df) = (w as f64, day.weekday as f64);
            let x = 96.0 + wf * WEEK.0 + df * DAY.0;
            let y = 146.0 + wf * WEEK.1 + df * DAY.1;
            let level = (day.count as f64 / max as f64).sqrt();
            let h = 2.5 + level * 92.0;
            let step = if day.count == 0 { 0 } else { ((level * 4.0).ceil() as usize).clamp(1, 4) };
            let color = t.ramp[step];
            let (wx, wy) = (WEEK.0 * GAP, WEEK.1 * GAP);
            let (dx, dy) = (DAY.0 * GAP, DAY.1 * GAP);
            let top = y - h;
            let _ = write!(
                body,
                r#"<path fill="{color}" d="M{x:.1} {top:.1}l{wx:.1} {wy:.1}l{dx:.1} {dy:.1}l{nwx:.1} {nwy:.1}z"/><path fill="{front}" d="M{fx:.1} {fy:.1}l{wx:.1} {wy:.1}v{h:.1}l{nwx:.1} {nwy:.1}z"/><path fill="{side}" d="M{sx:.1} {sy:.1}l{dx:.1} {dy:.1}v{h:.1}l{ndx:.1} {ndy:.1}z"/>"#,
                nwx = -wx,
                nwy = -wy,
                ndx = -dx,
                ndy = -dy,
                front = shade(color, 0.80),
                side = shade(color, 0.62),
                fx = x + dx,
                fy = top + dy,
                sx = x + wx,
                sy = top + wy,
            );
        }
        body.push_str("</g>\n");
    }
    let _ = write!(body, r#"<text class="s" x="32" y="368" font-size="44">{}</text><text class="m" x="32" y="392">CONTRIBUTIONS</text>"#, thousands(total));
    if let Some(p) = peak {
        let _ = write!(body, r#"<text class="m" x="968" y="392" text-anchor="end">PEAK {} ON {}</text>"#, p.count, p.date);
    }
    let css = ".w{transform-box:fill-box;transform-origin:50% 100%;animation:rise .9s cubic-bezier(.2,.8,.2,1) backwards}@keyframes rise{from{transform:scaleY(.04);opacity:0}}";
    frame(t, 1000, 420, &format!("{} contributions in the last 12 months", thousands(total)), css, &body)
}

/// The same skyline as a binary STL, which GitHub opens in its 3D viewer.
fn skyline_stl(weeks: &[Vec<Day>]) -> Vec<u8> {
    // Corner i of a box has x, y, z from bits 0, 1, 2. Faces wind outwards, in
    // pairs per side: -z, +z, -y, +y, -x, +x.
    const FACES: [[usize; 3]; 12] = [
        [0, 2, 3], [0, 3, 1], [4, 5, 7], [4, 7, 6], [0, 1, 5], [0, 5, 4],
        [2, 6, 7], [2, 7, 3], [0, 4, 6], [0, 6, 2], [1, 3, 7], [1, 7, 5],
    ];
    const NORMALS: [[f32; 3]; 6] = [
        [0.0, 0.0, -1.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0],
    ];
    let max = weeks.iter().flatten().map(|d| d.count).max().unwrap_or(0).max(1);
    let base = [-1.0, -1.0, -1.0, weeks.len() as f32 + 0.85, 7.85, 0.0];
    let bars = weeks.iter().enumerate().flat_map(|(w, week)| {
        week.iter().filter(|d| d.count > 0).map(move |d| {
            let (x, y) = (w as f32, 6.0 - d.weekday as f32);
            let h = 0.3 + 9.0 * (d.count as f32 / max as f32).sqrt();
            // Sink the bar into the base so the solids overlap.
            [x, y, -0.5, x + 0.85, y + 0.85, h]
        })
    });
    let boxes: Vec<[f32; 6]> = std::iter::once(base).chain(bars).collect();
    let mut out = vec![0u8; 80];
    out.extend(((boxes.len() * FACES.len()) as u32).to_le_bytes());
    for b in boxes {
        for (i, face) in FACES.into_iter().enumerate() {
            // GitHub's viewer lights the model from these; zeros render black.
            for n in NORMALS[i / 2] {
                out.extend(n.to_le_bytes());
            }
            for corner in face {
                for axis in 0..3 {
                    out.extend(b[axis + 3 * (corner >> axis & 1)].to_le_bytes());
                }
            }
            out.extend([0u8; 2]);
        }
    }
    out
}

fn telemetry(t: &Theme, counts: &[u64], repos: &[Value]) -> String {
    let sum = |key: &str| repos.iter().filter_map(|r| r[key].as_u64()).sum::<u64>();
    let (current, longest) = streaks(counts);
    let active = counts.iter().filter(|&&c| c > 0).count();
    let figures = [
        (thousands(sum("stargazerCount")), "STARS"),
        (thousands(sum("forkCount")), "FORKS"),
        (repos.len().to_string(), "SOURCE REPOS"),
        (active.to_string(), "ACTIVE DAYS"),
        (current.to_string(), "CURRENT STREAK"),
        (longest.to_string(), "LONGEST STREAK"),
    ];
    let mut body = header(t, 1000, "PUBLIC REPOSITORIES", "FIG. IV · TELEMETRY");
    for (i, (value, label)) in figures.iter().enumerate() {
        let x = 32 + i * 160;
        let _ = write!(body, r#"<text class="s" x="{x}" y="122" font-size="52">{value}</text><text class="m" x="{x}" y="150" font-size="12">{label}</text>"#);
    }

    let mut bytes: HashMap<&str, u64> = HashMap::new();
    for edge in repos.iter().filter_map(|r| r["languages"]["edges"].as_array()).flatten() {
        if let (Some(name), Some(size)) = (edge["node"]["name"].as_str(), edge["size"].as_u64()) {
            *bytes.entry(name).or_default() += size;
        }
    }
    let all: u64 = bytes.values().sum();
    let mut languages: Vec<(&str, u64)> = bytes.into_iter().collect();
    languages.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    let rest: u64 = languages.iter().skip(5).map(|l| l.1).sum();
    languages.truncate(5);
    if rest > 0 {
        languages.push(("Other", rest));
    }
    let _ = write!(body, r#"<path d="M32 176H968" stroke="{}" stroke-opacity=".35"/><g class="bar">"#, t.rule);
    let mut x = 32.0;
    for ((_, size), color) in languages.iter().zip(t.languages) {
        let w = 936.0 * *size as f64 / all.max(1) as f64;
        let _ = write!(body, r#"<rect x="{x:.1}" y="200" width="{w:.1}" height="14" fill="{color}"/>"#);
        x += w;
    }
    body.push_str("</g>");
    for (i, ((name, size), color)) in languages.iter().zip(t.languages).enumerate() {
        let x = 32 + i * 160;
        let _ = write!(
            body,
            r#"<rect x="{x}" y="237" width="10" height="10" fill="{color}"/><text class="m i" x="{tx}" y="247">{name}</text><text class="m" x="{tx}" y="266">{share:.1}%</text>"#,
            tx = x + 18,
            name = escape(name),
            share = 100.0 * *size as f64 / all.max(1) as f64,
        );
    }
    let css = ".bar{transform-origin:32px 0;animation:fill 1.2s cubic-bezier(.2,.8,.2,1) backwards}@keyframes fill{from{transform:scaleX(0)}}";
    frame(t, 1000, 290, "Public repository totals and languages by code size", css, &body)
}

fn system(t: &Theme, repo: &Value, title: &str, lines: [&str; 2]) -> String {
    let count = |key: &str| thousands(repo[key].as_u64().unwrap_or(0));
    let pushed = repo["pushedAt"].as_str().and_then(|d| d.get(..10)).unwrap_or("");
    let language = repo["primaryLanguage"]["name"].as_str().unwrap_or("");
    let mut body = header(t, 490, &escape(&language.to_uppercase()), &format!("PUSHED {pushed}"));
    let _ = write!(
        body,
        r#"<text class="s" x="32" y="104" font-size="36">{title}</text><text class="d" x="32" y="136">{}</text><text class="d" x="32" y="158">{}</text><text class="m i" x="32" y="196">{} STARS</text><text class="m" x="150" y="196">{} FORKS</text><text class="m r" x="458" y="196" text-anchor="end">OPEN →</text>"#,
        escape(lines[0]),
        escape(lines[1]),
        count("stargazerCount"),
        count("forkCount"),
    );
    let css = format!(".d{{font:16px -apple-system,'Segoe UI',Helvetica,Arial,sans-serif;fill:{}}}", t.mute);
    frame(t, 490, 220, title, &css, &body)
}

fn pipeline(t: &Theme) -> String {
    const NODES: [(&str, &str, f64, f64); 8] = [
        ("INTENT", "task", 92.0, 190.0),
        ("ROUTE", "pick topology", 252.0, 190.0),
        ("AGENT A", "worktree", 432.0, 108.0),
        ("AGENT B", "worktree", 432.0, 190.0),
        ("AGENT C", "worktree", 432.0, 272.0),
        ("MERGE", "synthesize", 612.0, 190.0),
        ("VERIFY", "run the tests", 762.0, 190.0),
        ("RECEIPT", "evidence", 912.0, 190.0),
    ];
    const EDGES: [(usize, usize, f64); 9] = [
        (0, 1, 0.0), (1, 2, 0.12), (1, 3, 0.12), (1, 4, 0.12), (2, 5, 0.36), (3, 5, 0.36), (4, 5, 0.36), (5, 6, 0.6), (6, 7, 0.78),
    ];
    let mut body = header(t, 1000, "HOW A RUN MOVES", "FIG. II · EVIDENCE BEFORE DONE");
    for (a, b, start) in EDGES {
        let (x1, y1) = (NODES[a].2 + 58.0, NODES[a].3);
        let (x2, y2) = (NODES[b].2 - 58.0, NODES[b].3);
        let mid = (x1 + x2) / 2.0;
        let d = format!("M{x1} {y1}C{mid} {y1} {mid} {y2} {x2} {y2}");
        let end = start + 0.14;
        let _ = write!(
            body,
            r#"<path d="{d}" fill="none" stroke="{rule}" stroke-width="1.5"/><circle class="motion" r="4.5" fill="{red}" opacity="0"><animateMotion dur="5s" repeatCount="indefinite" path="{d}" keyPoints="0;0;1;1" keyTimes="0;{start};{end:.2};1" calcMode="linear"/><animate attributeName="opacity" dur="5s" repeatCount="indefinite" calcMode="discrete" values="0;1;0" keyTimes="0;{on};{end:.2}"/></circle>"#,
            rule = t.rule,
            red = t.red,
            on = start.max(0.001),
        );
    }
    let _ = write!(
        body,
        r#"<path d="M762 218V322H252V224" fill="none" stroke="{red}" stroke-width="1.5" stroke-dasharray="5 6" class="retry"/><path d="M247 230L252 220L257 230Z" fill="{red}"/><text class="m r" x="612" y="342" text-anchor="middle">FAILED CHECK GOES BACK</text>"#,
        red = t.red,
    );
    for (name, sub, x, y) in NODES {
        let hot = name == "VERIFY";
        let (fill, text) = if hot { (t.red, t.paper) } else { (t.paper, t.ink) };
        let _ = write!(
            body,
            r#"<rect x="{}" y="{}" width="116" height="56" fill="{fill}" stroke="{}"/><text class="m" x="{x}" y="{}" text-anchor="middle" style="fill:{text}">{name}</text><text x="{x}" y="{}" text-anchor="middle" font-family="{SERIF}" font-style="italic" font-size="15" fill="{}">{sub}</text>"#,
            x - 58.0,
            y - 28.0,
            if hot { t.red } else { t.rule },
            y - 3.0,
            y + 16.0,
            if hot { t.paper } else { t.mute },
        );
    }
    let css = ".retry{animation:back 1.6s linear infinite}@keyframes back{to{stroke-dashoffset:-22}}";
    frame(t, 1000, 366, "A run: intent, route, parallel agents, merge, verify, receipt. A failed check goes back to routing.", css, &body)
}

fn parse_weeks(user: &Value) -> Option<Vec<Vec<Day>>> {
    let calendar = &user["contributionsCollection"]["contributionCalendar"];
    calendar["weeks"]
        .as_array()?
        .iter()
        .map(|week| {
            week["contributionDays"]
                .as_array()?
                .iter()
                .map(|d| {
                    Some(Day {
                        date: d["date"].as_str()?.to_owned(),
                        weekday: d["weekday"].as_u64()? as usize,
                        count: d["contributionCount"].as_u64()?,
                    })
                })
                .collect()
        })
        .collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let [_, input, out] = args.as_slice() else {
        return Err("usage: cards <data.json> <out-dir>".into());
    };
    let data: Value = serde_json::from_str(&fs::read_to_string(input)?)?;
    let user = &data["data"]["user"];
    let weeks = parse_weeks(user).ok_or("response has no contribution calendar")?;
    let total = user["contributionsCollection"]["contributionCalendar"]["totalContributions"]
        .as_u64()
        .ok_or("response has no contribution total")?;
    let repos = user["repositories"]["nodes"].as_array().ok_or("response has no repositories")?;
    let counts: Vec<u64> = weeks.iter().flatten().map(|d| d.count).collect();

    let out = Path::new(out);
    fs::create_dir_all(out)?;
    fs::write(out.join("skyline.stl"), skyline_stl(&weeks))?;
    for t in &THEMES {
        let save = |name: &str, svg: String| fs::write(out.join(format!("{name}-{}.svg", t.name)), svg);
        save("skyline", skyline(t, &weeks, total))?;
        save("telemetry", telemetry(t, &counts, repos))?;
        save("pipeline", pipeline(t))?;
        for (name, title, lines) in SYSTEMS {
            let repo = repos.iter().find(|r| r["name"] == name).ok_or_else(|| format!("repository {name} not found"))?;
            save(&format!("repo-{}", name.to_lowercase()), system(t, repo, title, lines))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_today_keeps_the_streak() {
        assert_eq!(streaks(&[1, 0, 2, 3, 0]), (2, 2));
        assert_eq!(streaks(&[1, 1, 1, 0, 0]), (0, 3));
        assert_eq!(streaks(&[]), (0, 0));
    }

    #[test]
    fn stl_is_closed_and_faces_outwards() {
        let day = Day { date: String::new(), weekday: 0, count: 4 };
        let stl = skyline_stl(&[vec![day]]);
        assert_eq!(stl.len(), 84 + 2 * 12 * 50);
        let f = |at: usize| f32::from_le_bytes(stl[at..at + 4].try_into().unwrap());
        for i in 0..24 {
            let v: Vec<f32> = (0..12).map(|k| f(84 + i * 50 + k * 4)).collect();
            let (a, b) = ([v[6] - v[3], v[7] - v[4], v[8] - v[5]], [v[9] - v[3], v[10] - v[4], v[11] - v[5]]);
            let cross = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
            let area = cross.iter().map(|c| c * c).sum::<f32>().sqrt();
            assert!((0..3).all(|k| (cross[k] / area - v[k]).abs() < 1e-5), "normal of face {i}");
        }
        // The signed volume equals the sum of both boxes only if every face winds outwards.
        let volume: f32 = (0..24)
            .map(|i| {
                let v: Vec<f32> = (0..9).map(|k| f(84 + i * 50 + 12 + k * 4)).collect();
                (v[0] * (v[4] * v[8] - v[5] * v[7]) - v[1] * (v[3] * v[8] - v[5] * v[6]) + v[2] * (v[3] * v[7] - v[4] * v[6])) / 6.0
            })
            .sum();
        let expected = 2.85 * 8.85 * 1.0 + 0.85 * 0.85 * 9.8;
        assert!((volume - expected).abs() < 0.01, "{volume} vs {expected}");
    }

    #[test]
    fn groups_digits() {
        assert_eq!(thousands(7), "7");
        assert_eq!(thousands(3178), "3,178");
        assert_eq!(thousands(1234567), "1,234,567");
    }
}
