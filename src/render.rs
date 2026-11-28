use crate::plan::html_escape;
use crate::submit::{Job, Preflight, Submitted};
use crate::traverse::ObjectRecord;
use astro_inventory::nav::render_navbar;
use chrono::{Local, TimeZone};
use percent_encoding::{percent_encode, AsciiSet, NON_ALPHANUMERIC};

/// Encodes a filesystem path for use as a query-string value: everything
/// non-alphanumeric except `/`. Without this a directory name containing `&`
/// or `#` silently truncates the `dir=` parameter.
pub const DIR_QUERY: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'/')
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

/// CSS for the dark theme (copied verbatim from astro_inventory_server.py).
pub const CSS: &str = r#"
  :root {
    --bg: #0b1020;
    --panel: #131a2e;
    --panel-2: #1a2340;
    --border: #26314f;
    --text: #e6ebf5;
    --muted: #8b96b3;
    --accent: #7c8cff;
    --accent-2: #5a6cf0;
    --ok-bg: #10331f; --ok-fg: #6ee7a0;
    --err-bg: #3a1520; --err-fg: #ff9db1;
    --warn-bg: #3a2f10; --warn-fg: #ffd97a;
    --red-bg: rgba(255, 99, 132, 0.12);
    --yellow-bg: rgba(255, 209, 102, 0.10);
  }
  * { box-sizing: border-box; }
  body {
    font-family: Inter, -apple-system, 'Segoe UI', Roboto, sans-serif;
    margin: 0; padding: 2em;
    background: radial-gradient(1200px 600px at 80% -10%, #1b2547 0%, var(--bg) 55%) fixed, var(--bg);
    color: var(--text);
  }
  h1 { font-size: 1.6em; font-weight: 700; letter-spacing: 0.3px; margin: 0 0 0.5em; }
  /* Global section links, rendered by `render_navbar` on every page. */
  .topnav { margin: 0 0 1em; font-size: .95em; }
  .topnav a { color: var(--accent); text-decoration: none; }
  .topnav a:hover { text-decoration: underline; }
  .topnav .cur { color: var(--text); font-weight: 700; }
  a { color: var(--accent); }
  .meta { color: var(--muted); margin-bottom: 1.2em; font-size: 14px; }
  .meta a { text-decoration: none; }
  .meta a:hover { text-decoration: underline; }
  table { border-collapse: separate; border-spacing: 0; width: 100%; font-size: 14px; background: var(--panel); border: 1px solid var(--border); border-radius: 10px; overflow: hidden; }
  th, td { padding: 10px 14px; text-align: left; border-bottom: 1px solid var(--border); }
  /* Auto layout still squeezes wrappable columns; forbidding wraps here tells
     the browser the filters column needs its full natural width. */
  th.col-filters, td.col-filters { white-space: nowrap; }
  th {
    background: var(--panel-2); color: var(--text);
    position: sticky; top: 0; user-select: none; font-size: 12px; text-transform: uppercase; letter-spacing: 0.6px; font-weight: 600;
  }
  th a { color: var(--text); text-decoration: none; }
  th a:hover { color: var(--accent); }
  th.sortable { cursor: pointer; }
  th.sortable:hover { color: var(--accent); }
  /* Only the staging table uses .num; right-aligning it makes the numeric
     columns read as numbers and makes the sort direction obvious. */
  td.num, th.num { text-align: right; }
  th .arrow { display: inline-block; font-size: 15px; font-weight: bold; margin-left: 6px; vertical-align: middle; color: var(--accent); }
  tbody tr { background: transparent; transition: background 0.12s; }
  tbody tr:hover { background: rgba(124, 140, 255, 0.07); }
  tr.red { background: var(--red-bg) !important; }
  tr.yellow { background: var(--yellow-bg) !important; }
  .thumbs img { max-height: 60px; max-width: 120px; margin: 2px; border: 1px solid var(--border); border-radius: 4px; vertical-align: middle; }
  .plan { font-size: 12px; }
  .plan-top { margin-bottom: 4px; }
  .badge { display: inline-block; background: var(--accent-2); color: #fff; border-radius: 10px; padding: 2px 9px; font-size: 11px; font-weight: 600; margin-right: 6px; }
  .badge-todo { background: var(--warn-fg); color: #221a00; margin-left: 6px; margin-right: 0; }
  .plan-link { display: inline-block; padding: 2px 10px; background: var(--accent-2); color: #fff; border-radius: 10px; text-decoration: none; font-size: 11px; font-weight: 600; }
  .plan-link:hover { background: var(--accent); }
  .plan-body { margin: 2px 0; line-height: 1.4; }
  .plan-meta { color: var(--muted); font-size: 11px; margin-top: 3px; }
  .btn { padding: 6px 14px; font-size: 13px; border: none; border-radius: 8px; cursor: pointer; font-weight: 600; }
  .btn-edit { background: var(--accent-2); color: #fff; }
  .btn-edit:hover { background: var(--accent); }
  .btn-del { background: #e05268; color: #fff; }
  .btn-del:hover { background: #f06a7d; }
  .addbox { border: 1px solid var(--border); border-radius: 12px; padding: 1.2em 1.4em; margin-bottom: 1.5em; background: var(--panel); }
  .addbox h2 { margin: 0 0 0.9em; font-size: 1.05em; font-weight: 600; }
  .addbox form { display: flex; align-items: center; gap: 0.6em; flex-wrap: wrap; }
  .addbox label { color: var(--muted); font-size: 13px; }
  .addbox select, .addbox input[type=text], .addbox input[type=number] {
    padding: 8px 10px; font-size: 14px; color: var(--text);
    background: var(--panel-2); border: 1px solid var(--border); border-radius: 8px;
  }
  .addbox input[type=text] { width: 240px; }
  .addbox input:focus, .addbox select:focus { outline: none; border-color: var(--accent); box-shadow: 0 0 0 3px rgba(124, 140, 255, 0.2); }
  .addbox button { padding: 8px 18px; font-size: 14px; cursor: pointer; border: none; border-radius: 8px; font-weight: 600; }
  .addbox button[type=button] { background: var(--panel-2); color: var(--text); border: 1px solid var(--border); }
  .addbox button[type=button]:hover { border-color: var(--accent); color: var(--accent); }
  .addbox button[type=submit] { background: var(--accent-2); color: #fff; }
  .addbox button[type=submit]:hover { background: var(--accent); }
  .filters {
    display: flex; align-items: center; gap: 0.7em; flex-wrap: wrap;
    border: 1px solid var(--border); border-radius: 12px; padding: 0.8em 1.2em;
    margin-bottom: 1.2em; background: var(--panel);
  }
  .filters label { color: var(--muted); font-size: 13px; }
  .filters select {
    padding: 7px 9px; font-size: 14px; color: var(--text);
    background: var(--panel-2); border: 1px solid var(--border); border-radius: 8px;
  }
  .filters select:focus { outline: none; border-color: var(--accent); box-shadow: 0 0 0 3px rgba(124, 140, 255, 0.2); }
  .filters button {
    padding: 7px 16px; font-size: 14px; cursor: pointer; border: none;
    border-radius: 8px; font-weight: 600; background: var(--accent-2); color: #fff;
  }
  .filters button:hover { background: var(--accent); }
  .filters a.clear { font-size: 13px; }
  .filters .filters-summary { margin-left: auto; color: var(--muted); font-size: 13px; }
  .flash { margin: 0.6em 0 0; padding: 0.6em 1em; border-radius: 8px; font-size: 14px; }
  .flash.ok { background: var(--ok-bg); color: var(--ok-fg); border: 1px solid #1d5c39; }
  .flash.error { background: var(--err-bg); color: var(--err-fg); border: 1px solid #6b2737; }
  /* Preflight state cells on the AstroBin submission page. */
  td.ok { color: var(--ok-fg); font-weight: 600; }
  td.bad { color: var(--err-fg); font-weight: 600; }
  .pager { margin: 1em 0; font-size: 14px; }
  .pager a, .pager span.cur {
    padding: 4px 11px; margin: 0 2px; border: 1px solid var(--border); border-radius: 8px;
    text-decoration: none; color: var(--text); display: inline-block;
  }
  .pager a:hover { border-color: var(--accent); color: var(--accent); }
  .pager span.cur { background: var(--accent-2); color: #fff; border-color: var(--accent-2); }
  .pager span.disabled { color: var(--muted); border-color: var(--border); }
  .sep { color: var(--muted); }
  a.del { color: #ff8fa3; }
  textarea.plan { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; width: 100%; box-sizing: border-box; background: var(--panel-2); color: var(--text); border: 1px solid var(--border); border-radius: 8px; padding: 10px; }
  textarea.desc { width: 100%; max-width: 980px; box-sizing: border-box; background: var(--panel-2); color: var(--text); border: 1px solid var(--border); border-radius: 8px; padding: 10px; font: inherit; }
  a.cancel { text-decoration: none; color: var(--accent); }
  button.danger { background: #e05268; color: #fff; border: none; padding: 8px 18px; border-radius: 8px; cursor: pointer; font-weight: 600; }
"#;

/// Column definition.
pub struct ColumnDef {
    pub key: &'static str,
    pub name: &'static str,
    pub sortable: bool,
    pub default_dir: &'static str,
}

/// All columns in display order.
pub const COLUMNS: &[ColumnDef] = &[
    ColumnDef { key: "project",   name: "Project",    sortable: true,  default_dir: "asc" },
    ColumnDef { key: "final",     name: "Final image", sortable: true,  default_dir: "asc" },
    ColumnDef { key: "latest",    name: "Latest image", sortable: true, default_dir: "desc" },
    ColumnDef { key: "telescope", name: "Telescope",  sortable: true,  default_dir: "asc" },
    ColumnDef { key: "object",    name: "Object",     sortable: true,  default_dir: "asc" },
    ColumnDef { key: "transit",   name: "Transit",    sortable: true,  default_dir: "asc" },
    ColumnDef { key: "total",     name: "Total exposure", sortable: true, default_dir: "desc" },
    ColumnDef { key: "size",      name: "Size (MB)",  sortable: true,  default_dir: "desc" },
    ColumnDef { key: "filters",   name: "Filters (count / duration / total)", sortable: false, default_dir: "" },
    ColumnDef { key: "masters",   name: "Master images", sortable: false, default_dir: "" },
    ColumnDef { key: "plan",      name: "Plan",       sortable: false, default_dir: "" },
    ColumnDef { key: "actions",   name: "Actions",    sortable: false, default_dir: "" },
];

/// Get column by key.
pub fn col_by_key(key: &str) -> Option<&'static ColumnDef> {
    COLUMNS.iter().find(|c| c.key == key)
}

/// Sort records by the given key and direction.
pub fn sort_records(records: &mut Vec<ObjectRecord>, key: &str, direction: &str) {
    let key = if col_by_key(key).map_or(true, |c| !c.sortable) {
        "latest"
    } else {
        key
    };

    let reverse = direction == "desc";

    records.sort_by(|a, b| {
        // Objects whose plan has a TODO section stay at the top of the list,
        // regardless of the selected column or direction. The comparison is
        // made before the direction is applied, so descending order cannot
        // push the TODO group to the bottom.
        let pinned = b.has_todo.cmp(&a.has_todo);
        if pinned != std::cmp::Ordering::Equal {
            return pinned;
        }
        let cmp = match key {
            "project" => {
                let av = if a.has_project { 1 } else { 0 };
                let bv = if b.has_project { 1 } else { 0 };
                av.cmp(&bv)
            }
            "final" => {
                let av = if a.has_final { 1 } else { 0 };
                let bv = if b.has_final { 1 } else { 0 };
                av.cmp(&bv)
            }
            "latest" => {
                let av = a.latest.map(|d| d.timestamp()).unwrap_or(0);
                let bv = b.latest.map(|d| d.timestamp()).unwrap_or(0);
                av.cmp(&bv)
            }
            "telescope" => a.telescope.cmp(&b.telescope),
            "object" => a.object.cmp(&b.object),
            "transit" => {
                let av = if rec_transit_sort(a) == 0.0 { 9999999999.0 } else { rec_transit_sort(a) };
                let bv = if rec_transit_sort(b) == 0.0 { 9999999999.0 } else { rec_transit_sort(b) };
                let av = av as i64;
                let bv = bv as i64;
                av.cmp(&bv)
            }
            "total" => {
                let av = crate::traverse::total_seconds(a);
                let bv = crate::traverse::total_seconds(b);
                av.partial_cmp(&bv).unwrap_or(std::cmp::Ordering::Equal)
            }
            "size" => {
                let av = a.size_bytes as f64;
                let bv = b.size_bytes as f64;
                av.partial_cmp(&bv).unwrap_or(std::cmp::Ordering::Equal)
            }
            _ => std::cmp::Ordering::Equal,
        };
        if reverse { cmp.reverse() } else { cmp }
    });
}

fn rec_transit_sort(rec: &ObjectRecord) -> f64 {
    rec.transit_sort
}

/// Inventory status filter: which project/master state to keep.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum StatusFilter {
    /// No status filter.
    #[default]
    Any,
    /// A `.pxiproject` exists but `master/` holds no finished image — the
    /// condition that paints a row yellow.
    MissingMaster,
    /// No `.pxiproject` anywhere in the object directory. Such rows are red
    /// unless a finished image was dropped into `master/` by hand.
    NoProject,
    /// `master/` holds a finished image, whatever the project state is.
    ImageAvailable,
    /// `master/` holds no finished image.
    ImageNotAvailable,
    /// `master/` holds a finished image that has never been registered to
    /// AstroBin (no `submitted.json` entry for the object).
    ImageNotSubmitted,
}

impl StatusFilter {
    /// Parse the `status` query value. Unknown values fall back to "Any" so a
    /// hand-edited URL cannot filter invisibly.
    pub fn parse(value: Option<&str>) -> Self {
        match value {
            Some("missing_master") => Self::MissingMaster,
            Some("no_project") => Self::NoProject,
            Some("image_available") => Self::ImageAvailable,
            Some("image_missing") => Self::ImageNotAvailable,
            Some("not_submitted") => Self::ImageNotSubmitted,
            _ => Self::Any,
        }
    }

    /// Query value for generated links; `None` for "Any status".
    pub fn query_value(self) -> Option<&'static str> {
        match self {
            Self::Any => None,
            Self::MissingMaster => Some("missing_master"),
            Self::NoProject => Some("no_project"),
            Self::ImageAvailable => Some("image_available"),
            Self::ImageNotAvailable => Some("image_missing"),
            Self::ImageNotSubmitted => Some("not_submitted"),
        }
    }

    fn matches(self, rec: &ObjectRecord, submitted: bool) -> bool {
        match self {
            Self::Any => true,
            Self::MissingMaster => rec.has_project && !rec.has_final,
            Self::NoProject => !rec.has_project,
            Self::ImageAvailable => rec.has_final,
            Self::ImageNotAvailable => !rec.has_final,
            Self::ImageNotSubmitted => rec.has_final && !submitted,
        }
    }
}

/// Query-string suffix carrying the active inventory filters. Every generated
/// link (sort headers, pager, page size, refresh) must include it, otherwise a
/// click would silently drop the filter.
pub fn filter_query_suffix(
    min_hours: Option<u32>,
    telescope: Option<&str>,
    status: StatusFilter,
) -> String {
    let mut suffix = String::new();
    if let Some(hours) = min_hours {
        suffix.push_str(&format!("&min_hours={hours}"));
    }
    if let Some(telescope) = telescope {
        let encoded = percent_encode(telescope.as_bytes(), NON_ALPHANUMERIC);
        suffix.push_str(&format!("&telescope={encoded}"));
    }
    if let Some(status) = status.query_value() {
        suffix.push_str(&format!("&status={status}"));
    }
    suffix
}

/// Does a record pass the index filters? Filters combine with AND.
///
/// `min_hours` keeps directories whose total exposure is **strictly** above
/// the threshold. `telescope` keeps a single telescope directory.
/// `status` keeps rows by project/master state.
/// `submitted` is whether the object is registered to AstroBin
/// (present in `submitted.json`).
pub fn record_matches_filters(
    rec: &ObjectRecord,
    min_hours: Option<u32>,
    telescope: Option<&str>,
    status: StatusFilter,
    submitted: bool,
) -> bool {
    if let Some(hours) = min_hours {
        if crate::traverse::total_seconds(rec) <= hours as f64 * 3600.0 {
            return false;
        }
    }
    if let Some(telescope) = telescope {
        if rec.telescope != telescope {
            return false;
        }
    }
    status.matches(rec, submitted)
}

/// The filter form shown above the inventory table. A GET form keeps the
/// filters bookmarkable and shareable, and the hidden inputs preserve the
/// current sort and page size when the filters are applied.
#[allow(clippy::too_many_arguments)]
pub fn render_filter_bar(
    min_hours: Option<u32>,
    telescope: Option<&str>,
    status: StatusFilter,
    telescopes: &[String],
    sort_key: &str,
    direction: &str,
    page_size: usize,
    shown: usize,
    total: usize,
) -> String {
    let hour_options = [
        (None, "Any exposure"),
        (Some(0u32), "More than 0 hours"),
        (Some(1), "More than 1 hour"),
        (Some(10), "More than 10 hours"),
    ];
    let hour_opts: Vec<String> = hour_options
        .iter()
        .map(|(value, label)| {
            let selected = if *value == min_hours { " selected" } else { "" };
            let value = value.map(|v| v.to_string()).unwrap_or_default();
            format!(
                "<option value=\"{value}\"{selected}>{label}</option>"
            )
        })
        .collect();

    // Same values as the "Add a new object" telescope dropdown: one entry per
    // telescope directory found in the inventory.
    let any_telescope = if telescope.is_none() { " selected" } else { "" };
    let telescope_opts: Vec<String> = std::iter::once(format!(
        "<option value=\"\"{any_telescope}>Any telescope</option>"
    ))
    .chain(telescopes.iter().map(|t| {
        let selected = if telescope == Some(t.as_str()) { " selected" } else { "" };
        format!(
            "<option value=\"{}\"{}>{}</option>",
            html_escape(t),
            selected,
            html_escape(t)
        )
    }))
    .collect();

    let status_options = [
        (StatusFilter::Any, "Any status"),
        (
            StatusFilter::MissingMaster,
            "Project present, master image missing",
        ),
        (StatusFilter::NoProject, "Project not present"),
        (StatusFilter::ImageAvailable, "Image available"),
        (StatusFilter::ImageNotAvailable, "Image not available"),
        (
            StatusFilter::ImageNotSubmitted,
            "Image available, not on AstroBin",
        ),
    ];
    let status_opts: Vec<String> = status_options
        .iter()
        .map(|(value, label)| {
            let selected = if *value == status { " selected" } else { "" };
            let query = value.query_value().unwrap_or("");
            format!("<option value=\"{query}\"{selected}>{label}</option>")
        })
        .collect();

    let clear_url = format!(
        "/?sort={sort_key}&dir={direction}&page=1&page_size={page_size}"
    );

    format!(
        "<form class=\"filters\" method=\"get\" action=\"/\">\
         <input type=\"hidden\" name=\"sort\" value=\"{sort_key}\">\
         <input type=\"hidden\" name=\"dir\" value=\"{direction}\">\
         <input type=\"hidden\" name=\"page_size\" value=\"{page_size}\">\
         <label for=\"min_hours\">Total exposure:</label>\
         <select name=\"min_hours\" id=\"min_hours\" onchange=\"this.form.submit()\" title=\"Only directories with more total exposure than this\">{hour_opts}</select>\
         <label for=\"telescope_filter\">Telescope:</label>\
         <select name=\"telescope\" id=\"telescope_filter\" onchange=\"this.form.submit()\" title=\"Only directories belonging to this telescope\">{telescope_opts}</select>\
         <label for=\"status\">Status:</label>\
         <select name=\"status\" id=\"status\" onchange=\"this.form.submit()\" title=\"Filter by project and master-image presence\">{status_opts}</select>\
         <a class=\"clear\" href=\"{clear_url}\" title=\"Remove all filters\">Clear</a>\
         <span class=\"filters-summary\">Showing {shown} of {total} directories</span>\
         </form>",
        hour_opts = hour_opts.join(""),
        telescope_opts = telescope_opts.join(""),
        status_opts = status_opts.join(""),
        clear_url = html_escape(&clear_url),
    )
}

/// Build the pager HTML.
pub fn render_pager(
    page: usize,
    pages: usize,
    total: usize,
    sort_key: &str,
    direction: &str,
    page_size: usize,
    filter_query: &str,
) -> String {
    if page_size == 0 {
        return format!("<span>{total} objects (paging disabled)</span>");
    }

    let pager_url = |page: usize| -> String {
        format!(
            "?sort={sort_key}&dir={direction}&page={page}&page_size={page_size}{filter_query}"
        )
    };

    let mut parts = Vec::new();

    if page > 1 {
        parts.push(format!(
            "<a href=\"{}\">&laquo; Prev</a>",
            pager_url(page - 1)
        ));
    } else {
        parts.push("<span class=\"disabled\">&laquo; Prev</span>".to_string());
    }

    // Page numbers: 1, current-1, current, current+1, last
    let mut nums: Vec<usize> = vec![1, pages, page.saturating_sub(1), page, page + 1];
    nums.retain(|n| *n >= 1 && *n <= pages);
    nums.sort();
    nums.dedup();

    let mut prev = 0;
    for n in nums {
        if n - prev > 1 {
            parts.push("…".to_string());
        }
        if n == page {
            parts.push(format!("<span class=\"cur\">{n}</span>"));
        } else {
            parts.push(format!("<a href=\"{}\">{n}</a>", pager_url(n)));
        }
        prev = n;
    }

    if page < pages {
        parts.push(format!(
            "<a href=\"{}\">Next &raquo;</a>",
            pager_url(page + 1)
        ));
    } else {
        parts.push("<span class=\"disabled\">Next &raquo;</span>".to_string());
    }

    parts.push(format!(
        "<span>Page {page} of {pages} &mdash; {total} objects</span>"
    ));

    parts.join(" ")
}

/// Build the page-size select control.
pub fn page_size_control(
    page_size: usize,
    sort_key: &str,
    direction: &str,
    filter_query: &str,
) -> String {
    let options = [(10usize, "10"), (20, "20"), (50, "50"), (100, "100"), (0, "All (no paging)")];
    let opts: Vec<String> = options
        .iter()
        .map(|(v, label)| {
            let selected = if *v == page_size { " selected" } else { "" };
            format!("<option value=\"{v}\"{selected}>{label}</option>")
        })
        .collect();

    let base = format!(
        "?sort={sort_key}&dir={direction}&page=1{filter_query}"
    );

    format!(
        "<span class=\"page-size\">Page size: \
         <select onchange=\"window.location.href='{}&page_size='+this.value\">{}</select></span>",
        base,
        opts.join("")
    )
}

/// Build sortable header cells.
pub fn render_header_cells(
    sort_key: &str,
    direction: &str,
    page_size: usize,
    filter_query: &str,
) -> String {
    let mut cells = Vec::new();

    for col in COLUMNS {
        if col.sortable {
            let arrow = if col.key == sort_key {
                if direction == "asc" {
                    "&#8593;"
                } else {
                    "&#8595;"
                }
            } else {
                "&#8597;"
            };

            let other_dir = if direction == "asc" { "desc" } else { "asc" };
            let url = if col.key == sort_key {
                format!(
                    "?sort={}&dir={}&page=1&page_size={}{filter_query}",
                    col.key, other_dir, page_size
                )
            } else {
                format!(
                    "?sort={}&dir={}&page=1&page_size={}{filter_query}",
                    col.key, col.default_dir, page_size
                )
            };

            cells.push(format!(
                "<th><a href=\"{}\">{}<span class=\"arrow\">{arrow}</span></a></th>",
                url,
                html_escape(col.name)
            ));
        } else {
            let cls = if col.key == "filters" { " class=\"col-filters\"" } else { "" };
            cells.push(format!(
                "<th{}>{}</th>",
                cls,
                html_escape(col.name)
            ));
        }
    }

    cells.join("\n")
}

/// Build the full index page HTML.
pub fn render_index_page(
    root: &str,
    location: &str,
    total: usize,
    total_all: usize,
    generated: &str,
    telescope_options: &str,
    flashes: &str,
    refresh_url: &str,
    filter_bar: &str,
    header_cells: &str,
    rows: &str,
    pager: &str,
) -> String {
    let objects = if total == total_all {
        format!("Objects: {total}")
    } else {
        format!("Objects: {total} of {total_all}")
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Astro Imaging Tracker</title>
<style>{css}</style>
</head>
<body>
{navbar}
<h1>Astro Imaging Tracker</h1>
<p class="meta">Root: {root} &middot; Location: {location} &middot; {objects} &middot; Generated: {gen}<br>
Click a column header to sort. <a href="{refresh_url}">Refresh scan</a></p>

<div class="addbox">
  <h2>Add a new object:</h2>
  <form method="post" action="/add">
    <label for="telescope">Telescope:</label>
    <select name="telescope" id="telescope" required>
      <option value="" disabled selected>— choose —</option>
      {telescope_options}
    </select>
    <label for="object">Object Name:</label>
    <input type="text" name="object" id="object" placeholder="e.g. M31" required>
    <label for="constellation">Constellation:</label>
    <input type="text" name="constellation" id="constellation" placeholder="e.g. Andromeda">
    <label for="ra">RA:</label>
    <input type="text" name="ra" id="ra" placeholder="e.g. 00h42m44s">
    <label for="dec">DEC:</label>
    <input type="text" name="dec" id="dec" placeholder="e.g. +41°16′09″">
    <label for="rotation">Rotation:</label>
    <input type="number" name="rotation" id="rotation" placeholder="e.g. 45" step="any">
    <label for="sample">Link:</label>
    <input type="text" name="sample" id="sample" placeholder="e.g. https://app.astrobin.com/...">
    <button type="button" id="populate-btn">Populate from Astrobin</button>
    <button type="submit">Add</button>
  </form>
  <script>
  // Server-side the name is normalised to ASCII alphanumerics (`/` kept as the
  // nesting separator); mirror that here so the user sees the final name.
  // NFD decomposition turns é into e + a combining mark, which the strip removes.
  function normName(s) {{ return s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/Æ/g, "AE").replace(/æ/g, "ae").replace(/ß/g, "ss").replace(/ẞ/g, "SS").replace(/Ð/g, "D").replace(/ð/g, "d").replace(/Đ/g, "D").replace(/đ/g, "d").replace(/Ď/g, "D").replace(/ď/g, "d").replace(/Ø/g, "O").replace(/ø/g, "o").replace(/Ř/g, "R").replace(/ř/g, "r").replace(/Ł/g, "L").replace(/ł/g, "l").split("/").map(function(seg) {{ return seg.replace(/[^A-Za-z0-9]/g, "_").replace(/_+/g, "_").replace(/^_+|_+$/g, ""); }}).join("/"); }}
  var objInput = document.getElementById('object');
  objInput.addEventListener('blur', function() {{ objInput.value = normName(objInput.value.trim()); }});
  document.getElementById('populate-btn').addEventListener('click', function() {{
    var link = document.getElementById('sample').value.trim();
    if (!link) {{ alert('Please enter an AstroBin link first.'); return; }}
    var slug = link.split('/').filter(Boolean).pop();
    if (!slug) {{ alert('Could not extract slug from link.'); return; }}
    this.disabled = true; this.textContent = 'Loading...';
    fetch('/astrobin/' + encodeURIComponent(slug))
      .then(function(r) {{ return r.json().then(function(d) {{ return {{ok: r.ok, data: d}}; }}); }})
      .then(function(res) {{
        if (!res.ok) throw new Error(res.data.error || 'Lookup failed');
        var d = res.data;
        if (d.name) document.getElementById('object').value = normName(d.name);
        if (d.constellation) document.getElementById('constellation').value = d.constellation;
        if (d.ra) document.getElementById('ra').value = d.ra;
        if (d.dec) document.getElementById('dec').value = d.dec;
      }})
      .catch(function(e) {{ alert('AstroBin lookup failed: ' + e.message); }})
      .finally(function() {{ document.getElementById('populate-btn').disabled = false; document.getElementById('populate-btn').textContent = 'Populate from Astrobin'; }});
  }});
  </script>
  {flashes}
</div>

{filter_bar}

<p class="pager">{pager}</p>

<table id="report">
<thead>
<tr>
{header_cells}
</tr>
</thead>
<tbody>
{rows}
</tbody>
</table>

<p class="pager">{pager}</p>
</body>
</html>
"#,
        css = CSS,
        root = html_escape(root),
        objects = objects,
        gen = html_escape(generated),
        refresh_url = html_escape(refresh_url),
        telescope_options = telescope_options,
        flashes = flashes,
        filter_bar = filter_bar,
        pager = pager,
        header_cells = header_cells,
        rows = rows,
        navbar = render_navbar("inventory"),
    )
}

/// Build the edit page HTML.
pub fn render_edit_page(
    telescope: &str,
    name: &str,
    plan_path: &str,
    content: &str,
    flashes: &str,
) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Astro Imaging Tracker</title>
<style>{css}</style>
</head>
<body>
{navbar}
{flashes}
<h1>Edit plan: {telescope}/{name}</h1>
<p class="meta">{plan_path}</p>
<form method="post" action="/edit/{telescope}/{name}">
  <textarea name="plan" class="plan" rows="24" cols="100" spellcheck="false">{content}</textarea>
  <p>
    <button type="submit">Save</button>
    <a href="/" class="cancel">Cancel</a>
  </p>
</form>
</body>
</html>
"#,
        css = CSS,
        telescope = html_escape(telescope),
        name = html_escape(name),
        plan_path = html_escape(plan_path),
        content = html_escape(content),
        flashes = flashes,
        navbar = render_navbar("inventory"),
    )
}

// --- Generic review ---------------------------------------------------------

// --- AstroBin submission ----------------------------------------------------

/// Host-only label for source links (full URL stays in the href and title).
fn short_source(url: &str) -> String {
    url.split('/').nth(2).unwrap_or(url).to_string()
}

/// The submission preview page. It shows the command the confirm POST runs, so
/// what you see is what gets written (the same view as the skill's `--dry-run`),
/// plus the engine preflight and the in-flight job status.
pub fn render_submit_preview(
    rec: &ObjectRecord,
    title: &str,
    argv: &[String],
    pf: &Preflight,
    submitted: Option<&Submitted>,
    job: Option<&Job>,
    chrome_note: Option<String>,
    description: Option<&crate::submit::ObjectDescription>,
    description_error: Option<&str>,
    desc_note: Option<&str>,
    back_url: Option<&str>,
    acquisition: Option<&crate::submit::AcquisitionInfo>,
) -> String {
    let master = crate::submit::master_file(rec);
    let (file_disp, size_disp) = match &master {
        Some(p) => {
            let mb = std::fs::metadata(p).map(|m| m.len() as f64 / 1048576.0).unwrap_or(0.0);
            (p.display().to_string(), format!("{mb:.1} MB"))
        }
        None => ("— no master JPEG in master/ —".to_string(), String::new()),
    };
    let setup = crate::submit::setup_by_telescope(&rec.telescope);
    let setup_disp = match setup {
        Some(s) => s.to_string(),
        None => format!("(no AstroBin setup mapping for {} — setup will be skipped)", rec.telescope),
    };

    let mut filter_rows = String::new();
    let mut total_frames = 0u64;
    let mut total_sec = 0.0f64;
    for (flt, st) in &rec.filters {
        total_frames += st.count;
        total_sec += st.seconds;
        filter_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
            html_escape(flt),
            st.count,
            crate::traverse::fmt_total(Some(st.seconds))
        ));
    }

    // Acquisition cell: prefer the exact per-frame header scan (FITS EXPTIME,
    // CR3 EXIF) the upload itself will import; fall back to the inventory
    // estimate when the scan is unavailable or found nothing.
    let acq_cells = match acquisition.filter(|a| a.has_frames()) {
        Some(a) => {
            let rows: Vec<String> = a
                .rows
                .iter()
                .map(|r| {
                    let flt = r
                        .filter
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(crate::traverse::filter_label)
                        .unwrap_or("no filter");
                    let iso = r.iso.map(|i| format!(" · ISO {i}")).unwrap_or_default();
                    let dur = if r.duration % 1.0 == 0.0 {
                        format!("{:.0} s", r.duration)
                    } else {
                        format!("{:.1} s", r.duration)
                    };
                    format!(
                        "<tr><td>{}</td><td>{}</td><td>{} × {dur}{iso}</td></tr>",
                        html_escape(&r.date),
                        html_escape(flt),
                        r.number
                    )
                })
                .collect();
            format!(
                "<b>{} frames · {}</b><br><span class=\"meta\">scanned from file headers (FITS/EXIF) — the upload imports exactly these rows</span><table><tr><th>Night</th><th>Filter</th><th>Frames</th></tr>{}</table>",
                a.frames,
                crate::traverse::fmt_total(Some(a.seconds)),
                rows.join("")
            )
        }
        None => format!(
            "{} frames · {} <span class=\"meta\">(inventory estimate; the upload rebuilds exact rows at run time)</span>",
            total_frames,
            crate::traverse::fmt_total(Some(total_sec))
        ),
    };

    let preflight_rows = [
        (format!("Chrome CDP port {}", crate::submit::CDP_PORT), pf.cdp_open, "the DevTools port the uploader connects to".to_string()),
        (
            "Chrome process".to_string(),
            pf.chrome_running,
            if pf.chrome_running {
                "running; the debug Chrome starts as a separate window from a copied profile"
            } else {
                "not running; the launcher starts one with the login profile"
            }
            .to_string(),
        ),
        ("node".to_string(), pf.node, "needed to run the uploader".to_string()),
        ("puppeteer-core".to_string(), pf.puppeteer, "the CDP client".to_string()),
        ("skill script".to_string(), pf.script, "the uploader engine".to_string()),
        ("pi (LLM phrasing)".to_string(), pf.pi, "optional, only for --llm-description".to_string()),
        ("Brave API key".to_string(), pf.brave_key, "optional, retrieval source".to_string()),
    ]
    .iter()
    .map(|(name, ok, note)| {
        format!(
            "<tr><td>{}</td><td class=\"{}\">{}</td><td class=\"meta\">{}</td></tr>",
            name,
            if *ok { "ok" } else { "bad" },
            if *ok { "ok" } else { "missing" },
            note
        )
    })
    .collect::<Vec<_>>()
    .join("");

    // Chrome actions: launching it is a side effect the user can trigger from
    // the page, so it gets its own button rather than a shell-command hint.
    // The debug Chrome runs on a copied profile (own --user-data-dir), so it
    // opens as a separate window even when the user's own Chrome is running.
    let chrome_block = if pf.cdp_open {
        match chrome_note {
            Some(n) => format!("<p class=\"meta\">{n}</p>"),
            None => String::new(),
        }
    } else {
        let note = chrome_note
            .map(|n| format!("<p class=\"meta\"><b>{n}</b></p>"))
            .unwrap_or_default();
        let launch = format!(
            "<form method=\"post\" action=\"/submit/chrome\" class=\"inline\"><input type=\"hidden\" name=\"telescope\" value=\"{t}\"><input type=\"hidden\" name=\"name\" value=\"{nm}\"><button type=\"submit\">Launch Chrome window with debug port</button></form>",
            t = html_escape(&rec.telescope),
            nm = html_escape(&rec.object)
        );
        let hint = if pf.chrome_running {
            "The button opens a separate Chrome window from a copy of your login profile with \
             the debug port enabled; your own Chrome windows stay untouched. Then confirm below."
        } else {
            "The button opens a Chrome window on the copied login profile with the debug port \
             enabled, then you can confirm below. A dry run needs no Chrome at all."
        };
        format!(
            "{note}<p class=\"meta\"><b>Chrome is not listening on CDP port {}.</b> {hint}</p><p>{launch}</p>",
            crate::submit::CDP_PORT
        )
    };

    // Description section: the LLM-generated text is shown here for review
    // and edit inside the confirm form; the upload uses exactly this text.
    let regen_action = format!(
        "/submit/{}/{}/regenerate-description",
        percent_encode(rec.telescope.as_bytes(), DIR_QUERY),
        percent_encode(rec.object.as_bytes(), DIR_QUERY)
    );
    let regen_form = format!(
        "<form method=\"post\" action=\"{regen_action}\" class=\"inline\"><button type=\"submit\" class=\"plain\">Regenerate</button></form>"
    );
    let desc_section = match (description, description_error) {
        (Some(d), _) => {
            let path = d.path.clone().unwrap_or_else(|| "?".to_string());
            let sources = d
                .sources
                .iter()
                .map(|u| format!("<a href=\"{}\" target=\"_blank\" rel=\"noreferrer\">{}</a>", html_escape(u), html_escape(&short_source(u))))
                .collect::<Vec<_>>()
                .join(" · ");
            format!(
                "<p class=\"meta\">Generated by the retrieval + LLM pipeline (path: <b>{path}</b>). Review and edit freely — Confirm uploads exactly this text. {regen_form}</p>\n<details class=\"meta\"><summary>Sources ({n})</summary><p>{sources}</p></details>",
                n = d.sources.len()
            )
        }
        (None, Some(e)) => format!(
            "<p class=\"meta\"><b>Could not generate a description:</b> {e} {regen_form} Leave the box empty and the upload engine will fetch its own.</p>",
            e = html_escape(e)
        ),
        (None, None) => format!(
            "<p class=\"meta\">No description generated yet. {regen_form} Leave the box empty and the upload engine will fetch its own.</p>"
        ),
    };
    let desc_note = desc_note
        .map(|n| format!("<p class=\"meta\"><b>{n}</b></p>"))
        .unwrap_or_default();
    let desc_text = description
        .and_then(|d| d.text.clone())
        .unwrap_or_default();
    // With a known referrer, link straight back to it (filters intact); with
    // only our own redirect chain behind us, fall back to the inventory.
    // Never history.back(): the 303 self-redirects (chrome, description,
    // regenerate) leave same-page history entries, so the first back lands on
    // another copy of this page and looks dead.
    let back_link = match back_url {
        Some(u) => format!("<a href=\"{}\" class=\"cancel\">← Back</a>", html_escape(u)),
        None => "<a href=\"/\" class=\"cancel\">← Back</a>".to_string(),
    };

    let cmd = format!(
        "NODE_PATH={} node {}",
        html_escape(&format!(
            "{}/{}",
            std::env::var("HOME").unwrap_or_default(),
            crate::submit::NODE_PATH_DIR
        )),
        argv.iter()
            .map(|a| if a.contains(' ') { format!("\"{a}\"") } else { html_escape(a) })
            .collect::<Vec<_>>()
            .join(" ")
    );

    let submitted_line = submitted.map(|s| {
        format!(
            "Submitted: <a href=\"{}\">{}</a> (draft, {})",
            html_escape(&s.url),
            html_escape(&s.slug),
            html_escape(&s.ts)
        )
    });

    let job_line = job.map(|j| {
        let (key, status, lines, done, ok, draft) = crate::submit::snapshot(j);
        let lines_html = lines
            .iter()
            .rev()
            .take(12)
            .map(|l| format!("<div class=\"meta\">{}</div>", html_escape(l)))
            .collect::<Vec<_>>()
            .join("");
        format!(
            "<b>{key} — {status}{run}{fail}</b><br>{lines}<br>{draft}",
            key = html_escape(&key),
            status = html_escape(&status),
            run = if done { "" } else { " (running)" },
            fail = if ok { "" } else { " — exit failed" },
            lines = lines_html,
            draft = draft
                .map(|d| format!("<a href=\"{}\">draft</a>", html_escape(&d)))
                .unwrap_or_default()
        )
    });

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>AstroBin submission</title>
<style>{css}</style>
</head>
<body>
{navbar}
<h1>AstroBin submission: {tel}/{name} {back_link}</h1>
<p class="meta">AstroBin's API is read-only, so this drives the web uploader
through a logged-in Chrome. The draft is left unpublished; the Publish button is
never pressed. One submission runs at a time.</p>
{submitted}
<h2>Will upload</h2>
<table>
<tr><th>File</th><td>{file} ({size})</td></tr>
<tr><th>Title</th><td>{title_disp}</td></tr>
<tr><th>AstroBin setup</th><td>{setup_disp}</td></tr>
<tr><th>Acquisition</th><td>{acq_cells}</td></tr>
</table>
<h2>Filters in inventory</h2>
<table><tr><th>Filter</th><th>Frames</th><th>Duration</th></tr>{filter_rows}</table>
<h2>Engine preflight</h2>
<table><tr><th>Component</th><th>State</th><th>Why</th></tr>{preflight_rows}</table>
{chrome_block}
<h2>Description</h2>
{desc_note}{desc_section}
<h2>Command the confirm button runs</h2>
<pre class="plan">{cmd}</pre>
<h2>Confirm</h2>
<form method="post" action="/submit">
  <input type="hidden" name="telescope" value="{tel_esc}">
  <input type="hidden" name="name" value="{name_esc}">
  <label for="title">Title:</label>
  <input type="text" id="title" name="title" value="{title_esc}">
  <p><label for="description">Description (uploaded exactly as shown):</label></p>
  <textarea id="description" name="description" rows="12" class="desc">{desc_esc}</textarea>
  <p class="meta">The checkboxes below apply only while the description box is empty.</p>
  <p>
    <label><input type="checkbox" name="auto_description" value="true" checked> auto description (Brave/Wikipedia)</label>
    <label><input type="checkbox" name="llm" value="true" checked> LLM phrasing (fact-guarded)</label>
    <label><input type="checkbox" name="no_setup" value="true"> skip setup</label>
    <label><input type="checkbox" name="no_acquisition" value="true"> skip acquisition</label>
    <label><input type="checkbox" name="dry_run" value="true"> dry run (no upload)</label>
  </p>
  <input type="hidden" name="confirm" value="yes">
  <button type="submit">Confirm submit</button>
  <a href="/" class="cancel">Cancel</a>
</form>
<h2>Status</h2>
<div id="jobstatus">{job_line}</div>
<script>
async function poll() {{
  try {{
    const r = await fetch('/submit/progress');
    const j = await r.json();
    const el = document.getElementById('jobstatus');
    if (!j) {{ el.textContent = 'idle'; return; }}
    el.textContent = j.key + ' — ' + j.status + (j.done ? '' : ' (running)');
    for (const l of j.lines.slice(-12).reverse()) {{
      const d = document.createElement('div');
      d.className = 'meta';
      d.textContent = l;
      el.appendChild(d);
    }}
    if (j.draft) {{
      const a = document.createElement('a');
      a.href = j.draft; a.textContent = 'draft';
      el.appendChild(document.createElement('br'));
      el.appendChild(a);
    }}
  }} catch (e) {{ /* server restarted mid-poll */ }}
}}
poll();
setInterval(poll, 2000);
</script>
</body>
</html>"#,
        css = CSS,
        navbar = render_navbar("inventory"),
        tel = html_escape(&rec.telescope),
        name = html_escape(&rec.object),
        submitted = submitted_line.unwrap_or_default(),
        file = html_escape(&file_disp),
        size = size_disp,
        title_disp = html_escape(title),
        setup_disp = html_escape(&setup_disp),
        acq_cells = acq_cells,
        filter_rows = filter_rows,
        preflight_rows = preflight_rows,
        chrome_block = chrome_block,
        desc_section = desc_section,
        desc_note = desc_note,
        back_link = back_link,
        desc_esc = html_escape(&desc_text),
        cmd = cmd,
        tel_esc = html_escape(&rec.telescope),
        name_esc = html_escape(&rec.object),
        title_esc = html_escape(title),
        job_line = job_line.unwrap_or_else(|| "idle".to_string()),
    )
}


/// Landing page listing every directory, under any review root, that holds
/// frames. Rows carry raw byte totals so sorting is numeric: ordering by the
/// display string puts `4.1 kB` below `64 B`.
pub fn render_review_index(roots: &[std::path::PathBuf], dirs: &[crate::review::ReviewDir]) -> String {
    let mut rows = String::new();
    if dirs.is_empty() {
        rows = r#"<tr><td colspan="4" class="meta">No directories containing FITS frames.</td></tr>"#.to_string();
    }
    for d in dirs {
        // Percent-encode for the query string (see DIR_QUERY).
        let q = percent_encode(d.path.as_bytes(), DIR_QUERY).to_string();
        // Same display convention as the inventory page's `Latest image`.
        let ts_disp = d.latest.and_then(|t| {
            Local
                .timestamp_opt(t, 0)
                .single()
                .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
        })
        .unwrap_or_else(|| "\u{2014}".to_string());
        rows.push_str(&format!(
            "<tr data-dir=\"{dirq}\" data-frames=\"{n}\" data-ts=\"{ts}\" data-bytes=\"{bytes}\"><td><a href=\"/review?dir={q}\">{label}</a></td><td class=\"num\">{n}</td><td class=\"num\">{ts_disp}</td><td class=\"num\">{sz}</td></tr>\n",
            q = html_escape(&q),
            label = html_escape(&d.label),
            dirq = html_escape(&d.label),
            n = d.frames,
            ts = d.latest.unwrap_or(0),
            ts_disp = html_escape(&ts_disp),
            bytes = d.bytes,
            sz = human_bytes(d.bytes),
        ));
    }
    let roots_txt = roots
        .iter()
        .map(|r| r.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let html = r####"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Review directories</title>
<style>__CSS__</style>
</head>
<body>
__NAVBAR__
<h1>Review directories</h1>
<p class="meta">Roots: __ROOTS__</p>
<p class="meta">Pick <strong>one</strong> directory. The review never touches a whole root.</p>
<table id="dirs">
<thead><tr>
<th class="sortable" data-key="dir">Directory<span class="arrow"></span></th>
<th class="sortable num" data-key="frames">Frames<span class="arrow"></span></th>
<th class="sortable num" data-key="latest">Latest image<span class="arrow"></span></th>
<th class="sortable num" data-key="size">Size<span class="arrow"></span></th>
</tr></thead>
<tbody>
__ROWS__
</tbody>
</table>
<script>
"use strict";
// Client-side sort: the table is a few hundred rows and the byte totals are
// already computed server-side, so a round trip per click buys nothing.
(function () {
  const tb = document.querySelector("#dirs tbody");
  const ths = Array.from(document.querySelectorAll("th.sortable"));
  // Newest first: the point of the column is to find where the recent frames are.
  let key = "latest", dir = -1;
  const NUM = { frames: "frames", size: "bytes", latest: "ts" };
  function apply() {
    const rows = Array.from(tb.querySelectorAll("tr"));
    rows.sort((a, b) => {
      const col = NUM[key];
      if (col) return (+a.dataset[col] - +b.dataset[col]) * dir;
      return (a.dataset[key] || "").localeCompare(b.dataset[key] || "") * dir;
    });
    for (const r of rows) tb.appendChild(r);
    for (const th of ths)
      th.querySelector(".arrow").textContent =
        th.dataset.key === key ? (dir === 1 ? "\u25b2" : "\u25bc") : "";
  }
  for (const th of ths) {
    th.addEventListener("click", () => {
      const k = th.dataset.key;
      if (k === key) dir = -dir;
      else { key = k; dir = NUM[k] ? -1 : 1; } // counts and sizes read best high-first
      apply();
    });
  }
  apply();
})();
</script>
</body>
</html>"####;
    html.replace("__CSS__", CSS)
        .replace("__NAVBAR__", &render_navbar("staging"))
        .replace("__ROOTS__", &html_escape(&roots_txt))
        .replace("__ROWS__", &rows)
}

pub fn human_bytes(n: u64) -> String {
    const UNITS: [&str; 5] = ["B", "kB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut u = 0;
    while v >= 1000.0 && u < UNITS.len() - 1 {
        v /= 1000.0;
        u += 1;
    }
    if u == 0 {
        format!("{n} B")
    } else {
        format!("{v:.1} {}", UNITS[u])
    }
}

/// The keyboard-driven review screen for **any** directory: mark files, then
/// move / copy / symlink / delete the marked set. All data arrives from
/// `/review/manifest`.
///
/// There is **no destination dropdown in the bar**: Move / Copy / Symlink open
/// a dedicated destination screen with its own dropdown, a free-text path box
/// (any directory inside a review root, creatable on the spot), a
/// create-directory control, destination stats (existing-file count and
/// duplicate-name list), and a confirm button. Delete opens the confirm
/// overlay directly.
///
/// `nav_repeat_ms` is the autorepeat throttle for the arrow keys, injected from
/// config so the scroll rate is tunable without touching the page.
pub fn render_review(
    dir: &str,
    nav_repeat_ms: u64,
    tel_only: Option<&[String]>,
    suggest_tel: Option<&str>,
    staging: bool,
) -> String {
    let html = r####"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Review</title>
<style>
__CSS__
body { margin: 0; background: #111; color: #ddd; }
#bar { position: sticky; top: 0; background: #1b1b1b; border-bottom: 1px solid #333;
       padding: 8px 12px; display: flex; gap: 12px; align-items: center;
       justify-content: center; flex-wrap: wrap; z-index: 5; font-size: .95em; }
#bar a { color: var(--accent); text-decoration: none; }
/* The shared navbar needs no override here: the shared body padding gives
   the same 2em inset as every other page. */
#dir { font-weight: 600; word-break: break-all; }
.badge { padding: 2px 8px; border-radius: 3px; font-size: 12px; font-weight: 700; }
.b-mark { background: #2c6e49; color: #fff; }
#stage { text-align: center; padding: 10px 12px 70px; }
/* Mouse-driven navigation, pinned to the bottom of the viewport. */
#nav { position: fixed; bottom: 0; left: 0; right: 0; background: #1b1b1b;
       border-top: 1px solid #333; padding: 8px 12px; display: flex;
       gap: 12px; justify-content: center; z-index: 5; }
#img { max-width: 100%; max-height: 76vh; background: #000; border: 1px solid #333; }
#meta { font-size: 12px; color: #999; margin-top: 8px; word-break: break-all; }
#grp { color: var(--accent); font-weight: 600; }
#overlay { position: fixed; inset: 0; background: #111; display: none;
           overflow: auto; padding: 20px 24px; z-index: 10; }
#overlay.show { display: block; }
#dstscreen { position: fixed; inset: 0; background: #111; display: none;
             overflow: auto; padding: 20px 24px; z-index: 11; }
#dstscreen.show { display: block; }
#dstinfo { font-size: 13px; margin: 12px 0 16px; }
#dstinfo ul { margin: 4px 0 8px 18px; }
table { border-collapse: collapse; width: 100%; font-size: 12px; margin: 8px 0 16px; }
td, th { padding: 4px 8px; border-bottom: 1px solid #2a2a2a; text-align: left; }
td.num { text-align: right; }
.col { color: #f88; }
/* One uniform style for every button; the only variations are the disabled
   state and the destructive Apply/Confirm buttons, which read red. The
   selected operation is tracked by the `active` class alone — it carries no
   styling. */
button { padding: 6px 14px; background: #333; border: 0; color: #fff;
         cursor: pointer; border-radius: 3px; font-size: 13px; }
button:disabled { color: #777; cursor: default; }
/* The one deliberate exception: the destructive Apply/Confirm buttons on the
   confirmation surfaces read red. */
#btnApply, #btnConfirm { background: #8b2635; }
#btnApply:hover, #btnConfirm:hover { background: #a52f44; }
select { background: #222; color: #ddd; border: 1px solid #444; padding: 4px; max-width: 320px; }
#newname { background: #222; color: #ddd; border: 1px solid #444; padding: 4px; }
#load { color: #9ab; padding: 30px; }
.prog { height: 10px; background: #222; border: 1px solid #444; margin: .5em 0; max-width: 420px; }
.probar { height: 100%; width: 0%; background: var(--accent); transition: width .3s; }
</style>
</head>
<body data-dir="__DIR__" data-repeat="__REPEAT__">
__NAVBAR__
<div id="bar">
  <span id="dir">__DIR__</span>
  <span id="counter"></span>
  <span id="grp"></span>
  <span id="ops">
    <button class="opbtn active" data-op="move" title="Move the marked files to a destination directory — they leave this directory">Move</button>
    <button class="opbtn" data-op="copy" title="Copy the marked files to a destination directory — this directory keeps the originals">Copy</button>
    <button class="opbtn" data-op="symlink" title="Create symbolic links to the marked files in a destination directory — the files themselves stay here">Symlink</button>
    <button class="opbtn" data-op="delete" title="Permanently delete the marked files &mdash; this cannot be undone">Delete</button>
  </span>
  <label>sort <select id="sort" title="Choose the order in which frames are shown in the slideshow">
    <option value="star">&#9733; star tail (&sigma;)</option>
    <option value="med">median (faintest first)</option>
  </select></label>
  <span id="badge" class="badge b-mark" style="display:none"></span>
</div>
<div id="stage">
  <div id="load">Scanning&hellip;</div>
  <img id="img" alt="" style="display:none">
  <div id="meta"></div>
</div>
<div id="nav">
  <button id="btnHome" title="Jump to the first frame (key: Home)">&#9198;</button>
  <button id="btnPrev" title="Go to the previous frame (shortcut: &larr;)">&#9664; Previous</button>
  <button id="btnMarkNext" title="Mark the current frame and advance to the next (shortcut: Space)">Mark + Next (Space)</button>
  <button id="btnToggle" title="Mark or unmark the current frame without advancing (shortcut: M)">Toggle mark (M)</button>
  <button id="btnAll" class="plain" title="Mark every frame in this directory (shortcut: A)">Mark all (A)</button>
  <button id="btnNone" class="plain" title="Remove the mark from every frame (shortcut: U)">Unmark all (U)</button>
  <button id="btnInv" class="plain" title="Toggle the mark of every frame (shortcut: I)">Invert (I)</button>
  <button id="btnNext" title="Go to the next frame (shortcut: &rarr;)">Next &#9654;</button>
  <button id="btnEnd" title="Jump to the last frame (key: End)">&#9197;</button>
</div>
<div id="overlay">
  <h2>Confirm</h2>
  <div id="sum"></div>
  <div id="rmsrcrow2">
    <label><input id="rmsrcdel" type="checkbox" title="After the files are deleted, remove the now-empty directory (kept if it still holds files)"> delete directory once files are deleted</label>
  </div>
  <button id="btnApply" disabled title="Apply the operation to the marked files — press twice to confirm">Apply</button>
  <button id="btnClose" class="plain" title="Close this panel and return to the slideshow (shortcut: Esc)">Close (Esc)</button>
  <div id="result"></div>
</div>
<div id="dstscreen">
  <h2 id="dsttitle">Destination</h2>
  <div id="dstpick">
    <select id="tel" title="Telescope containing the destination directory"></select>
    <span id="drill"></span>
    <input id="newname" type="text" size="18" placeholder="new folder name" title="Create a new folder here: type a name and press Create or Enter">
    <button id="btnNew" title="Create the new folder at the drilled location and select it as the destination">Create</button>
    <span id="newmsg" class="col" style="display:none"></span>
  </div>
  <div id="dstinfo"></div>
  <div id="rmsrcrow" style="display:none">
    <label><input id="rmsrc" type="checkbox" title="After the move finishes, remove the now-empty source directory (kept if it still holds files)"> remove source directory once move is complete</label>
  </div>
  <button id="btnConfirm" disabled title="Perform the operation on the marked files — press twice to confirm">Confirm</button>
  <button id="btnDstBack" class="plain" title="Return to the slideshow without doing anything (shortcut: Esc)">Back (Esc)</button>
  <div id="dstresult"></div>
  <div id="filelist"></div>
</div>
<script>
"use strict";
const DIR = document.body.dataset.dir;
// Staging-move hints, embedded by the server (null for ordinary review
// directories). TEL_ONLY restricts the telescope select to the real
// telescope folders (staging's Syncthing children); SUGGEST_TEL preselects
// the telescope the reviewed directory itself belongs to.
const TEL_ONLY = __TELONLY__;
const SUGGEST_TEL = __SUGGEST__;
const IS_STAGING = __STAGING__;
// Autorepeat throttle, from config: a held arrow scrolls at 1000/ms frames per
// second. Marks must never machine-gun, so only the nav keys honour repeat.
const REPEAT_MS = parseInt(document.body.dataset.repeat, 10) || 500;
const $ = (id) => document.getElementById(id);

// Marks are persisted: deletes and moves are permanent, so losing them to a
// reload, a discarded tab, or a crash is worse than a stale mark. Keyed by
// directory so two tabs never cross over. Only marked files are stored.
const LKEY = "marks4:" + DIR;
let marks = {};
try {
  const old = JSON.parse(localStorage.getItem(LKEY) || "{}");
  for (const k in old) if (old[k]) marks[k] = true;
} catch (e) { marks = {}; }
const saveMarks = () => localStorage.setItem(LKEY, JSON.stringify(marks));
const isMarked = (f) => !!marks[f.path];
const setMark = (f, on) => { if (on) marks[f.path] = true; else delete marks[f.path]; };

let manifest = { groups: [] };
let frames = [];
let i = 0;
let lastNav = 0;   // throttle for held arrow keys
let dest = "";
let destFiles = new Set();
let destInfo = null;   // last /review/destinfo payload for the chosen path

const OP_LABEL = { move: "Move", copy: "Copy", symlink: "Symlink", delete: "Delete" };
// The pressed action button is the state. Move/Copy/Symlink open the
// destination screen (`pendingOp` is the op being confirmed there); Delete
// opens the confirm overlay directly.
let op = "move";
let pendingOp = null;
const curOp = () => op;

function setOp(o) {
  op = o;
  for (const b of document.querySelectorAll("#ops .opbtn"))
    b.classList.toggle("active", b.dataset.op === o);
}

const collides = (f) => destFiles.has(f.name);

function flat() {
  const mode = $("sort").value;
  frames = [];
  for (const g of manifest.groups) {
    const fs = g.frames.slice();
    if (mode === "med") fs.sort((a, b) => a.median - b.median);
    // Default: star tail — how far the bright pixels reach above the sky,
    // in noise units. Bare sky (~4) sinks, star fields rise.
    else fs.sort((a, b) => b.star_signal - a.star_signal);
    const label = (g.imagetype || "?") + " \u00b7 " + (g.filter || "?") + " (" + fs.length + ")";
    for (const f of fs) { f.grp = label; frames.push(f); }
  }
  if (i >= frames.length) i = 0;
}

const src = (f) => "/review/preview?path=" + encodeURIComponent(f.path);

// 4 px frame around the stage image in the colour of the filter the frame was
// taken through: S purple, H red, O blue-green, L white, R yellow-red, G green,
// B blue. `filter` is the label from `traverse::filter_label`; frames with no
// filter letter arrive as "—" and get DSLR gray.
const FILTER_BORDER = {
  "SII": "#A020F0", "Ha": "#FF3030", "OIII": "#00E5CC", "Luminance": "#FFFFFF",
  "Red": "#FFB000", "Green": "#30C050", "Blue": "#3070FF",
};
const borderFor = (f) => FILTER_BORDER[f.filter] || "#808080";

// The badge reports the total number of marked files and disappears when
// nothing is marked. The current frame's own status lives on the meta line
// (label + yellow) and as a yellow ring around the image.
function setBadge() {
  const n = markedFiles().length;
  const b = $("badge");
  b.style.display = n ? "" : "none";
  b.className = "badge b-mark";
  b.textContent = n + " marked";
  const m = frames[i] ? isMarked(frames[i]) : false;
  const st = $("mstat");
  if (st) st.textContent = m ? "MARKED" : "UNMARKED";
  $("meta").style.color = m ? "#FFD700" : "";
  // Marked files wear a yellow ring around the filter-colour frame. outline
  // draws outside the border, so the filter colour stays visible underneath,
  // and setBadge repaints it on every mark change (Space, mark-all, invert).
  $("img").style.outline = m ? "3px solid #FFD700" : "none";
}

function show() {
  if (!frames.length) {
    $("img").style.display = "none";
    $("load").style.display = "";
    $("load").textContent = "No images here.";
    $("counter").textContent = ""; $("grp").textContent = ""; $("meta").textContent = "";
    setBadge();
    for (const id of ["btnHome", "btnPrev", "btnMarkNext", "btnToggle", "btnNext", "btnEnd"]) $(id).disabled = true;
    return;
  }
  const f = frames[i];
  $("load").style.display = "none";
  $("img").style.display = "";
  $("img").src = src(f);
  $("img").style.border = "4px solid " + borderFor(f);
  $("counter").textContent = (i + 1) + " / " + frames.length;
  $("grp").textContent = f.grp;
  $("meta").innerHTML = f.name + " &middot; " + f.exptime + "s &middot; "
    + f.width + "\u00d7" + f.height + " &middot; med " + f.median.toFixed(1)
    + " &middot; \u03c3 " + f.sigma.toFixed(2) + " &middot; sky/\u03c3 " + f.quality.toFixed(1)
    + " &middot; <span id=\"mstat\"></span>";
  setBadge();
  // Warm the browser cache for the next frame so the slideshow stays instant.
  if (frames[i + 1]) new Image().src = src(frames[i + 1]);
  // Bottom nav: the arrows are inert at the ends of the sequence.
  $("btnHome").disabled = i === 0;
  $("btnPrev").disabled = i === 0;
  $("btnNext").disabled = i >= frames.length - 1;
  $("btnEnd").disabled = i >= frames.length - 1;
}

// Space marks the current frame and advances: the culling gesture is one key
// and never needs a look-back.
function toggleMark() {
  const f = frames[i]; if (!f) return;
  setMark(f, !isMarked(f));
  saveMarks(); setBadge();
  if (i < frames.length - 1) { i++; show(); }
}
// Toggle without advancing: for reviewing the current frame up close.
function toggleMarkStay() {
  const f = frames[i]; if (!f) return;
  setMark(f, !isMarked(f));
  saveMarks(); setBadge();
}
function markAll() {
  for (const f of frames) setMark(f, true);
  saveMarks(); setBadge();
}
function unmarkAll() {
  marks = {};
  saveMarks(); setBadge();
}
function invertMarks() {
  for (const f of frames) setMark(f, !isMarked(f));
  saveMarks(); setBadge();
}

const markedFiles = () => frames.filter(isMarked);

function renderSummary() {
  const sel = markedFiles();
  const o = curOp();
  let h = "<h3>" + OP_LABEL[o] + " <b>" + sel.length + "</b> of " + frames.length
     + " file" + (frames.length === 1 ? "" : "s") + "</h3>";
  if (!sel.length) h += "<p class=col>Nothing is marked \u2014 there is nothing to do.</p>";
  if (o === "delete")
    h += "<p class=col>Deletes are permanent and cannot be undone.</p>";
  else
    h += "<p class=meta>Press " + OP_LABEL[o] + " to choose a destination and confirm.</p>";
  if (sel.length) {
    h += "<table><tr><th>file</th><th>sky/\u03c3</th></tr>";
    const cap = 200;
    for (const f of sel.slice(0, cap))
      h += "<tr><td>" + f.name + "</td><td class=num>" + f.quality.toFixed(1) + "</td></tr>";
    h += "</table>";
    if (sel.length > cap)
      h += "<p class=meta>\u2026 and " + (sel.length - cap) + " more</p>";
  }
  $("sum").innerHTML = h;
  $("result").textContent = "";
  // The directory tidy-up can only succeed when the selection drains the
  // directory — hide the checkbox whenever images would be left behind.
  $("rmsrcrow2").style.display =
    o === "delete" && sel.length && sel.length === frames.length ? "" : "none";
  // Only Delete is applied from this overlay; the other three operations are
  // confirmed on the destination screen.
  const btn = $("btnApply");
  btn.style.display = o === "delete" ? "" : "none";
  btn.disabled = !sel.length;
  btn.textContent = "Apply";
  btn.dataset.armed = "";
}

async function applyAll() {
  const btn = $("btnApply");
  const sel = markedFiles();
  const o = curOp();
  // Nothing marked means nothing to POST: restate the summary instead, which
  // also disarms the button (a stale armed button would fire an empty apply).
  if (!sel.length) { renderSummary(); return; }
  // Two-step confirm: the summary states the operation and the quantity, and
  // the button repeats them on the confirm press.
  if (btn.dataset.armed !== "1") {
    btn.dataset.armed = "1";
    btn.textContent = "Confirm \u2014 " + OP_LABEL[o] + " " + sel.length
      + " file" + (sel.length === 1 ? "" : "s") + " (cannot be undone)";
    return;
  }
  btn.disabled = true;
  const body = { dir: DIR, op: o, dst: null, files: sel.map((f) => f.path),
    remove_src_dir: $("rmsrcdel").checked };
  const stopProg = startProgress($("result"));
  let rep;
  try {
    const r = await fetch("/review/apply", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });
    const txt = await r.text();
    try {
      rep = JSON.parse(txt);
      if (typeof rep !== "object") rep = { moved: 0, copied: 0, linked: 0, deleted: 0, errors: [String(rep)] };
    } catch { rep = { moved: 0, copied: 0, linked: 0, deleted: 0, errors: [txt || ("HTTP " + r.status)] }; }
  } catch (e) {
    stopProg();
    $("result").textContent = "Apply failed: " + e;
    btn.disabled = false;
    return;
  }
  stopProg();
  for (const f of sel) delete marks[f.path];
  saveMarks();
  let h = "<p>Moved " + rep.moved + ", copied " + rep.copied + ", symlinked "
     + rep.linked + ", deleted " + rep.deleted + ".</p>";
  if (rep.errors && rep.errors.length) {
    h += "<p class=col>" + rep.errors.length + " problem(s), not rolled back:</p><ul>";
    for (const e of rep.errors) h += "<li class=col>" + e + "</li>";
    h += "</ul>";
  }
  // Re-fetch the now-drained directory rather than trusting local state.
  // Best-effort: a refresh hiccup must not hide the outcome or the return.
  try {
    const m = await (await fetch("/review/manifest?dir=" + encodeURIComponent(DIR))).json();
    manifest = m; flat(); show();
    await onDest();
  } catch {}
  // Restate the summary against the new state — this disarms Apply and
  // disables it when nothing is left marked — then show the outcome.
  renderSummary();
  $("result").innerHTML = h;
  // A completed delete from staging: give the user two seconds to read the
  // outcome, then hand them back to a freshly loaded staging index.
  if (IS_STAGING && rep.deleted && !(rep.errors && rep.errors.length)) backToStaging($("result"));
}

// The destination screen: one drill-down picker (telescope select + cascading
// subdirectory dropdowns), an inline create-folder row, destination stats,
// and the confirm button. Reached only by pressing Move / Copy / Symlink.
async function openDestScreen(o) {
  pendingOp = o;
  const n = markedFiles().length;
  $("dsttitle").textContent = OP_LABEL[o] + " " + n + " file" + (n === 1 ? "" : "s") + " to\u2026";
  $("dstresult").textContent = "";
  if (!$("newname").dataset.touched) $("newname").value = DIR.split("/").filter(Boolean).pop();
  $("newmsg").style.display = "none";
  // Full list of what is about to be affected, below all the controls.
  const sel = markedFiles();
  // The source tidy-up can only succeed when the move drains the directory.
  $("rmsrcrow").style.display =
    o === "move" && sel.length && sel.length === frames.length ? "" : "none";
  let fh = "<p><b>" + sel.length + " marked file" + (sel.length === 1 ? "" : "s") + ":</b></p><ul>";
  for (const f of sel) fh += "<li>" + f.name + "</li>";
  fh += "</ul>";
  $("filelist").innerHTML = fh;
  disarmConfirm();
  $("dstscreen").classList.add("show");
  await onDest();
}

// The chosen destination: telescope path + drilled segments.
function currentPath() {
  const p = TELPATH[$("tel").value] || "";
  if (!p) return "";
  return DRILL.length ? p + "/" + DRILL.join("/") : p;
}

async function onDest() {
  dest = currentPath();
  if (dest) localStorage.setItem("reviewdst:" + DIR, dest);
  destFiles = new Set();
  destInfo = null;
  if (dest) {
    try {
      const r = await fetch("/review/destinfo?dir=" + encodeURIComponent(dest));
      if (r.ok) {
        destInfo = await r.json();
        for (const n of (destInfo.names || [])) destFiles.add(n);
      }
    } catch (e) { /* the info panel is advisory; apply re-checks every name */ }
  }
  renderDstInfo();
}

// Basic destination facts, recomputed whenever the selection or the marks
// change: how many files are already there, and how many of the marked files
// would collide by name.
function renderDstInfo() {
  const sel = markedFiles();
  const btn = $("btnConfirm");
  if (!dest) {
    $("dstinfo").innerHTML = "<p class=col>Choose a destination directory.</p>";
    btn.disabled = true;
    return;
  }
  const clash = sel.filter(collides);
  const nFiles = destInfo ? destInfo.files : destFiles.size;
  let h = "<p><b>" + dest + "</b></p><ul>"
    + "<li>Existing files: " + nFiles + "</li>"
    + "<li>Duplicate file names: " + clash.length + (clash.length ? " \u26a0" : "") + "</li></ul>";
  if (clash.length) {
    h += "<ul>";
    for (const f of clash.slice(0, 50)) h += "<li class=col>" + f.name + "</li>";
    h += "</ul>";
    if (clash.length > 50) h += "<p class=meta>\u2026 and " + (clash.length - 50) + " more</p>";
    h += "<p class=meta>Duplicates are never overwritten \u2014 they are reported as failures.</p>";
  }
  $("dstinfo").innerHTML = h;
  btn.disabled = !sel.length;
}

function disarmConfirm() {
  const btn = $("btnConfirm");
  btn.dataset.armed = "";
  btn.textContent = "Confirm";
}

async function confirmApply() {
  const btn = $("btnConfirm");
  const sel = markedFiles();
  if (!sel.length || !dest) return;
  // Two-step confirm: the first press restates the operation, quantity, and
  // destination on the button itself.
  if (btn.dataset.armed !== "1") {
    btn.dataset.armed = "1";
    btn.textContent = "Confirm \u2014 " + OP_LABEL[pendingOp] + " " + sel.length
      + " file" + (sel.length === 1 ? "" : "s") + " \u2192 " + dest;
    return;
  }
  btn.disabled = true;
  const body = { dir: DIR, op: pendingOp, dst: dest, files: sel.map((f) => f.path),
    remove_src_dir: pendingOp === "move" && $("rmsrc").checked };
  const stopProg = startProgress($("dstresult"));
  let rep;
  try {
    const r = await fetch("/review/apply", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });
    const txt = await r.text();
    try {
      rep = JSON.parse(txt);
      if (typeof rep !== "object") rep = { moved: 0, copied: 0, linked: 0, deleted: 0, errors: [String(rep)] };
    } catch { rep = { moved: 0, copied: 0, linked: 0, deleted: 0, errors: [txt || ("HTTP " + r.status)] }; }
  } catch (e) {
    stopProg();
    $("dstresult").textContent = "Apply failed: " + e;
    btn.disabled = false;
    return;
  }
  stopProg();
  for (const f of sel) delete marks[f.path];
  saveMarks();
  let h = "<p>Moved " + rep.moved + ", copied " + rep.copied + ", symlinked "
     + rep.linked + ", deleted " + rep.deleted + ".</p>";
  if (rep.errors && rep.errors.length) {
    h += "<p class=col>" + rep.errors.length + " problem(s), not rolled back:</p><ul>";
    for (const e of rep.errors) h += "<li class=col>" + e + "</li>";
    h += "</ul>";
  }
  $("dstresult").innerHTML = h;
  // A completed move from staging: arm the two-second return **before** the
  // best-effort refresh below, so a refresh hiccup cannot cancel it.
  if (IS_STAGING && pendingOp === "move" && rep.moved && !(rep.errors && rep.errors.length))
    backToStaging($("dstresult"));
  // Re-fetch the now-drained directory and the refreshed destination stats.
  try {
    const m = await (await fetch("/review/manifest?dir=" + encodeURIComponent(DIR))).json();
    manifest = m; flat(); show();
    await onDest();
  } catch {}
  disarmConfirm();
  btn.disabled = false;
}

// Paint a countdown hint under an apply result and, after two seconds, leave
// the review page for the staging index. The cache-busting query guarantees a
// fresh listing (a source directory may have been removed by the tidy-up).
// Draw a determinate progress bar in `el` fed by /review/progress while an
// apply POST is in flight. Returns the stop function; call it when the POST
// lands. The server counts files, not bytes, so the bar is approximate for
// mixed-size moves — good enough to show the job is alive and how far along.
function startProgress(el) {
  el.innerHTML = '<div class="prog"><div class="probar"></div></div>'
    + '<p class="progtxt">working\u2026</p>';
  const bar = el.querySelector(".probar");
  const txt = el.querySelector(".progtxt");
  const timer = setInterval(async () => {
    try {
      const p = await (await fetch("/review/progress")).json();
      if (p && p.total) {
        bar.style.width = Math.round(100 * p.done / p.total) + "%";
        txt.textContent = p.done + " / " + p.total + " files";
      }
    } catch {}
  }, 400);
  return () => clearInterval(timer);
}

function backToStaging(el) {
  el.insertAdjacentHTML("beforeend",
    "<p style=\"color:#888\">Returning to staging\\u2026</p>");
  setTimeout(() => location.replace("/staging?t=" + Date.now()), 2000);
}

async function loadDests() {
  const r = await fetch("/review/destinations");
  if (!r.ok) return;
  const ds = await r.json();
  // Telescope choices are the telescopes already in the list (`CCD/tel`,
  // `CCD/tel/obj` labels, so the telescope is segment 1): creating a whole
  // new telescope is a separate decision and stays on the index form.
  const ts = $("tel");
  ts.innerHTML = "";
  // Absolute path of each telescope (label `root/tel`), the anchor for the
  // drill-down dropdowns.
  TELPATH = {};
  for (const d of ds) {
    const parts = d.label.split("/");
    if (parts.length === 2) TELPATH[parts[1]] = d.path;
  }
  SUBDIRS.clear();
  // Telescope options: the server-narrowed list for staging moves, else every
  // telescope already in the destination list.
  const telNames = TEL_ONLY && TEL_ONLY.length ? TEL_ONLY : Object.keys(TELPATH);
  for (const t of [...telNames].sort()) {
    if (!(t in TELPATH)) continue;
    const x = document.createElement("option"); x.value = t; x.textContent = t; ts.appendChild(x);
  }
  // Default: the remembered destination (last used for this directory), else
  // the server-suggested telescope, else a fuzzy match of the reviewed
  // directory's basename, else — for staging moves — the first telescope.
  const base = DIR.split("/").filter(Boolean).pop().toLowerCase();
  const guess = ds.find((d) => d.name.toLowerCase() === base)
             || ds.find((d) => d.name.toLowerCase().includes(base) || base.includes(d.name.toLowerCase()));
  const firstTel = ts.options.length ? TELPATH[ts.options[0].value] : "";
  // The config telescope mapping wins over the remembered destination, unless
  // the remembered one already lies inside the mapped telescope — then its
  // deeper (object-level) path is kept.
  const sug = SUGGEST_TEL && TELPATH[SUGGEST_TEL] ? TELPATH[SUGGEST_TEL] : "";
  const mem = localStorage.getItem("reviewdst:" + DIR) || "";
  const def = (sug && (mem === sug || mem.startsWith(sug + "/"))) ? mem
            : sug || mem || (guess && guess.path) || (IS_STAGING ? firstTel : "");
  setDrillFromPath(def);
  if (!$("tel").value && ts.options.length) $("tel").value = ts.options[0].value;
  await renderDrill();
  await onDest();
}

// Drill-down destination picker: each select lists the existing
// subdirectories of the level above (from /review/subdirs), so the hierarchy
// can be walked to any depth without typing a path. DRILL holds the chosen
// segments below the telescope; the destination is wherever the chain points,
// and the name input creates a new folder inside the deepest chosen level.
const DRILL = [];
const SUBDIRS = new Map();
let TELPATH = {};

async function subdirs(path) {
  if (SUBDIRS.has(path)) return SUBDIRS.get(path);
  let list = [];
  try {
    const r = await fetch("/review/subdirs?dir=" + encodeURIComponent(path));
    if (r.ok) list = await r.json();
  } catch (e) { /* no drill options rather than an error toast */ }
  SUBDIRS.set(path, list);
  return list;
}

async function renderDrill() {
  const box = $("drill");
  box.innerHTML = "";
  let path = TELPATH[$("tel").value] || "";
  for (let level = 0; level <= DRILL.length && path; level++) {
    const subs = await subdirs(path);
    if (!subs.length) break;
    const sel = document.createElement("select");
    sel.title = "Drill into an existing subdirectory, or leave it on \u201Chere\u201D";
    const stay = document.createElement("option");
    stay.value = "";
    stay.textContent = "\u2014 here \u2014";
    sel.appendChild(stay);
    for (const s of subs) { const o = document.createElement("option"); o.value = s; o.textContent = s; sel.appendChild(o); }
    sel.value = level < DRILL.length ? DRILL[level] : "";
    sel.addEventListener("change", () => {
      DRILL.length = level;
      if (sel.value) DRILL.push(sel.value);
      renderDrill();
      onDest();
    });
    box.appendChild(sel);
    box.appendChild(document.createTextNode(" "));
    path = level < DRILL.length ? path + "/" + DRILL[level] : "";
  }
}

// Point the picker at an absolute path: find the telescope containing it and
// replay the remaining segments as drill selections.
function setDrillFromPath(p) {
  DRILL.length = 0;
  if (!p) return;
  for (const t of Object.keys(TELPATH)) {
    const base = TELPATH[t];
    if (p === base) { $("tel").value = t; return; }
    if (p.startsWith(base + "/")) {
      $("tel").value = t;
      DRILL.push(...p.slice(base.length + 1).split("/"));
      return;
    }
  }
}

// `/` is the nesting separator; everything else non-alphanumeric becomes `_`,
// matching the server-side normalisation in create_object. NFD decomposition
// turns é into e + a combining mark, which the strip removes; the ligature and
// slashed-letter replacements have no decomposition form.
function foldAcc(s) {
  return s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/Æ/g, "AE").replace(/æ/g, "ae").replace(/ß/g, "ss").replace(/ẞ/g, "SS").replace(/Ð/g, "D").replace(/ð/g, "d").replace(/Đ/g, "D").replace(/đ/g, "d").replace(/Ď/g, "D").replace(/ď/g, "d").replace(/Ø/g, "O").replace(/ø/g, "o").replace(/Ř/g, "R").replace(/ř/g, "r").replace(/Ł/g, "L").replace(/ł/g, "l");
}

function normName(s) {
  return foldAcc(s).split("/").map(seg => seg.replace(/[^A-Za-z0-9]/g, "_").replace(/_+/g, "_").replace(/^_+|_+$/g, "")).join("/");
}

async function createDest() {
  const tel = $("tel").value, leaf = normName($("newname").value.trim());
  const name = [...DRILL, leaf].filter(Boolean).join("/");
  const msg = $("newmsg");
  if (!tel || !leaf) { msg.textContent = "Choose a telescope and enter a name."; msg.style.display = ""; return; }
  const btn = $("btnNew");
  btn.disabled = true;
  try {
    const r = await fetch("/review/newdest", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ telescope: tel, name }),
    });
    if (!r.ok) {
      // The handler's error body is plain text, not JSON.
      msg.textContent = await r.text();
      msg.style.display = "";
      return;
    }
    const j = await r.json();
    $("newname").dataset.touched = "";
    $("newmsg").style.display = "none";
    await loadDests();
    setDrillFromPath(j.path);
    await renderDrill();
    await onDest();
  } catch (e) {
    msg.textContent = "create failed: " + e;
    msg.style.display = "";
  } finally {
    btn.disabled = false;
  }
}

document.addEventListener("keydown", (e) => {
  const t = e.target;
  if (t && (t.tagName === "INPUT" || t.tagName === "SELECT" || t.tagName === "TEXTAREA")) {
    if (e.key === "Escape") t.blur();
    return;
  }
  // Marks must never machine-gun, but browsing should: arrows keep autorepeat
  // so holding one scrolls the set, throttled by REPEAT_MS (config) so the OS
  // repeat rate cannot outrun image loading (a cold preview is ~270 ms).
  const NAV = ["ArrowRight", "ArrowLeft"];
  if (!NAV.includes(e.key) && e.repeat) return;
  if (e.repeat && performance.now() - lastNav < REPEAT_MS) return;
  switch (e.key) {
    case " ": e.preventDefault(); toggleMark(); break;
    case "u": case "U": unmarkAll(); break;
    case "a": case "A": markAll(); break;
    case "m": case "M": toggleMarkStay(); break;
    case "i": case "I": invertMarks(); break;
    case "ArrowRight": e.preventDefault(); lastNav = performance.now(); if (i < frames.length - 1) { i++; show(); } break;
    case "ArrowLeft": e.preventDefault(); lastNav = performance.now(); if (i > 0) { i--; show(); } break;
    case "Home": e.preventDefault(); if (i !== 0) { i = 0; show(); } break;
    case "End": e.preventDefault(); { const last = frames.length - 1; if (i !== last) { i = last; show(); } } break;
    case "Escape": $("overlay").classList.remove("show"); $("dstscreen").classList.remove("show"); break;
  }
});

$("sort").addEventListener("change", () => { flat(); show(); });
for (const b of Array.from(document.querySelectorAll("#ops .opbtn"))) {
  // Pressing an action states the operation and opens its confirmation
  // screen, so the gesture is: mark, press the button, choose a destination,
  // confirm. Delete needs no destination and goes straight to the overlay.
  b.addEventListener("click", () => {
    setOp(b.dataset.op);
    if (b.dataset.op === "delete") {
      renderSummary();
      $("overlay").classList.add("show");
    } else {
      openDestScreen(b.dataset.op);
    }
  });
}
$("tel").addEventListener("change", () => { DRILL.length = 0; renderDrill(); onDest(); });
$("btnNew").addEventListener("click", createDest);
$("btnConfirm").addEventListener("click", confirmApply);
$("btnDstBack").addEventListener("click", () => $("dstscreen").classList.remove("show"));
$("newname").addEventListener("input", () => { $("newname").dataset.touched = "1"; });
$("newname").addEventListener("blur", () => { $("newname").value = normName($("newname").value.trim()); });
$("newname").addEventListener("keydown", (e) => {
  if (e.key === "Enter") { e.preventDefault(); createDest(); }
});
$("btnAll").addEventListener("click", markAll);
// Bottom navigation bar: the same gestures as the keyboard, for the mouse.
$("btnPrev").addEventListener("click", () => { if (i > 0) { i--; show(); } });
$("btnHome").addEventListener("click", () => { if (i !== 0) { i = 0; show(); } });
$("btnEnd").addEventListener("click", () => { const last = frames.length - 1; if (i !== last) { i = last; show(); } });
$("btnNext").addEventListener("click", () => { if (i < frames.length - 1) { i++; show(); } });
$("btnMarkNext").addEventListener("click", toggleMark);
$("btnToggle").addEventListener("click", toggleMarkStay);
$("btnNone").addEventListener("click", unmarkAll);
$("btnInv").addEventListener("click", invertMarks);

$("btnClose").addEventListener("click", () => $("overlay").classList.remove("show"));
$("btnApply").addEventListener("click", applyAll);

(async () => {
  const t0 = Date.now();
  $("load").textContent = "Scanning " + DIR + "\u2026";
  const tick = setInterval(() => {
    $("load").textContent = "Scanning " + DIR + "\u2026 " + ((Date.now() - t0) / 1000).toFixed(1) + "s";
  }, 250);
  try {
    const r = await fetch("/review/manifest?dir=" + encodeURIComponent(DIR));
    if (!r.ok) { $("load").textContent = "Manifest failed: " + r.status; return; }
    manifest = await r.json();
  } finally {
    clearInterval(tick);
  }
  if (manifest.errors && manifest.errors.length) console.warn("scan errors", manifest.errors);
  flat();
  show();
  loadDests();
})();
</script>
</body>
</html>"####;
    html.replace("__CSS__", CSS)
        .replace("__NAVBAR__", &render_navbar("staging"))
        .replace("__DIR__", &html_escape(dir))
        .replace("__REPEAT__", &nav_repeat_ms.to_string())
        .replace(
            "__TELONLY__",
            &match tel_only {
                Some(t) if !t.is_empty() => serde_json::to_string(t).unwrap_or_else(|_| "null".into()),
                _ => "null".into(),
            },
        )
        .replace(
            "__SUGGEST__",
            &serde_json::to_string(&suggest_tel).unwrap_or_else(|_| "null".into()),
        )
        .replace("__STAGING__", if staging { "true" } else { "false" })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::ReviewDir;

    fn tmpdir(tag: &str) -> std::path::PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("astro_render_test_{}_{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    /// Every column must be sortable, and sorting has to key off raw numbers:
    /// ordering by the display string puts "4.1 kB" below "64 B".
    #[test]
    fn review_index_exposes_numeric_sort_keys_for_every_column() {
        let root = tmpdir("idx");
        let dirs = vec![
            ReviewDir {
                path: root.join("big").to_string_lossy().into_owned(),
                label: "root/big".into(),
                frames: 1,
                bytes: 4096,
                latest: Some(1762000000),
            },
            ReviewDir {
                path: root.join("small").to_string_lossy().into_owned(),
                label: "root/small".into(),
                frames: 9,
                bytes: 64,
                latest: None,
            },
        ];
        let roots = [root.to_path_buf()];
        let html = render_review_index(&roots, &dirs);

        for k in ["dir", "frames", "latest", "size"] {
            assert!(
                html.contains(&format!("data-key=\"{k}\"")),
                "column {k} must be sortable"
            );
        }
        assert!(html.contains("data-bytes=\"4096\""), "raw total missing");
        assert!(html.contains("data-bytes=\"64\""), "raw total missing");
        assert!(html.contains("data-frames=\"9\""), "frame count key missing");
        assert!(html.contains("data-dir=\"root/big\""), "string sort key missing");
        // The recency column sorts on raw unix seconds; an unstampable directory
        // sorts as 0 (oldest), not as a string.
        assert!(html.contains("data-ts=\"1762000000\""), "timestamp key missing");
        assert!(html.contains("data-ts=\"0\""), "missing timestamp must sort as 0");
        let expected = chrono::Local
            .timestamp_opt(1762000000, 0)
            .single()
            .unwrap()
            .format("%Y-%m-%d %H:%M")
            .to_string();
        assert!(
            html.contains(&expected),
            "timestamp display must match the inventory page's format"
        );
        assert!(html.contains("\u{2014}"), "unstamped directory shows an em dash");
        assert!(
            html.contains("let key = \"latest\", dir = -1;"),
            "the index must open newest-first"
        );
        // Display text stays human-readable.
        assert!(html.contains("4.1 kB") && html.contains("64 B"), "display size wrong");
        std::fs::remove_dir_all(&root).ok();
    }

    fn record_with_exposure(seconds: f64, has_project: bool, has_final: bool) -> ObjectRecord {
        use crate::traverse::FilterStats;
        use std::collections::BTreeMap;

        let mut filters = BTreeMap::new();
        filters.insert(
            "L".to_string(),
            FilterStats {
                count: 1,
                seconds,
                durations: BTreeMap::new(),
            },
        );
        ObjectRecord {
            telescope: "10RC".to_string(),
            object: "M42".to_string(),
            path: std::path::PathBuf::from("/data/Astro/CCD/10RC/M42"),
            filters,
            cr2cr3_count: 0,
            latest: None,
            has_project,
            has_final,
            size_bytes: 0,
            final_images: Vec::new(),
            plan: None,
            has_todo: false,
            plan_mtime: None,
            transit: None,
            transit_sort: 0.0,
        }
    }

    /// Exposure filters are strict (`>` not `>=`) and combine with the
    /// project-without-master filter using AND.
    #[test]
    fn filters_keep_total_exposure_above_the_threshold_and_missing_masters() {
        let no_exposure = record_with_exposure(0.0, false, false);
        let exactly_1h = record_with_exposure(3600.0, false, false);
        let over_1h = record_with_exposure(3600.1, false, false);
        let over_10h_no_master = record_with_exposure(10.0 * 3600.0 + 1.0, true, false);
        let over_10h_with_master = record_with_exposure(10.0 * 3600.0 + 1.0, true, true);

        let keep = |rec: &ObjectRecord, hours: Option<u32>, status: StatusFilter| {
            record_matches_filters(rec, hours, None, status, false)
        };
        let any = StatusFilter::Any;

        assert!(!keep(&no_exposure, Some(0), any), "0h exactly is not > 0h");
        assert!(keep(&exactly_1h, Some(0), any));
        assert!(!keep(&exactly_1h, Some(1), any), "1h exactly is not > 1h");
        assert!(keep(&over_1h, Some(1), any));
        assert!(keep(&over_10h_no_master, Some(10), any));
        assert!(!keep(&over_1h, Some(10), any));

        // Missing master = project present, final image absent.
        let missing = StatusFilter::MissingMaster;
        assert!(keep(&over_10h_no_master, None, missing));
        assert!(!keep(&over_10h_with_master, None, missing));
        assert!(!keep(&over_1h, None, missing), "no project");
        assert!(keep(&over_10h_no_master, Some(1), missing));
        assert!(
            !keep(&over_1h, Some(10), missing),
            "filters must AND"
        );
    }

    /// The telescope dropdown narrows to one telescope directory, and the
    /// status dropdown can select directories with no `.pxiproject` at all.
    #[test]
    fn telescope_and_status_filters_narrow_the_list() {
        let mut rc = record_with_exposure(3600.0, true, false);
        rc.telescope = "10RC".to_string();
        let mut esprit = record_with_exposure(3600.0, false, false);
        esprit.telescope = "Esprit100".to_string();
        // A finished image without a .pxiproject is still "project not present".
        let mut orphan = record_with_exposure(3600.0, false, true);
        orphan.telescope = "8RC".to_string();

        let any = StatusFilter::Any;
        assert!(record_matches_filters(&rc, None, Some("10RC"), any, false));
        assert!(!record_matches_filters(&esprit, None, Some("10RC"), any, false));
        assert!(record_matches_filters(&esprit, None, Some("Esprit100"), any, false));

        let no_project = StatusFilter::NoProject;
        assert!(record_matches_filters(&esprit, None, None, no_project, false));
        assert!(record_matches_filters(&orphan, None, None, no_project, false));
        assert!(!record_matches_filters(&rc, None, None, no_project, false));

        // Filters still combine with AND.
        assert!(!record_matches_filters(
            &esprit,
            Some(1),
            Some("10RC"),
            no_project,
            false
        ));
        assert!(record_matches_filters(
            &esprit,
            Some(0),
            Some("Esprit100"),
            no_project,
            false
        ));
    }

    /// "Image available, not on AstroBin" keeps objects whose finished image
    /// has no submitted-registry entry, and only those.
    #[test]
    fn not_on_astrobin_requires_a_master_and_absence_from_the_registry() {
        let mut rc = record_with_exposure(3600.0, true, true);
        rc.telescope = "10RC".to_string();
        let not_submitted = StatusFilter::ImageNotSubmitted;
        assert!(record_matches_filters(&rc, None, None, not_submitted, false));
        assert!(!record_matches_filters(&rc, None, None, not_submitted, true));
        // No finished image: excluded regardless of registry state.
        let mut empty = record_with_exposure(3600.0, true, false);
        empty.telescope = "10RC".to_string();
        assert!(!record_matches_filters(&empty, None, None, not_submitted, false));
        assert_eq!(StatusFilter::parse(Some("not_submitted")), not_submitted);
        assert_eq!(not_submitted.query_value(), Some("not_submitted"));
    }

    /// The filter form must show the active selection, preserve sort/page
    /// size, and report how many directories survived the filter.
    #[test]
    fn filter_bar_shows_the_active_selection_and_the_filtered_count() {
        let telescopes = vec!["10RC".to_string(), "Esprit100".to_string()];
        let html = render_filter_bar(
            Some(10),
            Some("Esprit100"),
            StatusFilter::NoProject,
            &telescopes,
            "latest",
            "desc",
            20,
            7,
            300,
        );
        assert!(html.contains("<option value=\"10\" selected>More than 10 hours</option>"));
        assert!(
            html.contains("<option value=\"Esprit100\" selected>Esprit100</option>"),
            "the selected telescope must be marked"
        );
        assert!(
            html.contains("<option value=\"no_project\" selected>Project not present</option>"),
            "the status dropdown needs a project-not-present option"
        );
        assert!(html.contains(
            "<option value=\"missing_master\">Project present, master image missing</option>"
        ));
        assert!(html.contains("Showing 7 of 300 directories"));
        assert!(html.contains("name=\"sort\" value=\"latest\""));
        assert!(html.contains("name=\"dir\" value=\"desc\""));
        assert!(html.contains("name=\"page_size\" value=\"20\""));

        let plain = render_filter_bar(
            None,
            None,
            StatusFilter::Any,
            &telescopes,
            "latest",
            "desc",
            20,
            300,
            300,
        );
        assert!(plain.contains("<option value=\"\" selected>Any exposure</option>"));
        assert!(plain.contains("<option value=\"\" selected>Any telescope</option>"));
        assert!(plain.contains("<option value=\"\" selected>Any status</option>"));
        // The telescope filter offers exactly the telescopes the add form
        // offers, plus the "Any telescope" entry.
        assert!(plain.contains("<option value=\"10RC\">10RC</option>"));
        assert!(plain.contains("<option value=\"Esprit100\">Esprit100</option>"));
    }

    /// Once a filter is active, sorting/paging/page-size/refresh links must
    /// carry it; otherwise a single click silently drops the filter.
    #[test]
    fn active_filters_survive_sort_pager_and_page_size_links() {
        let q = filter_query_suffix(Some(10), Some("Esprit100"), StatusFilter::MissingMaster);
        assert_eq!(q, "&min_hours=10&telescope=Esprit100&status=missing_master");

        let headers = render_header_cells("latest", "desc", 20, &q);
        assert!(
            headers.contains("min_hours=10&telescope=Esprit100&status=missing_master"),
            "sort links lose filters"
        );

        let pager = render_pager(2, 3, 50, "latest", "desc", 20, &q);
        assert!(
            pager.contains("page=3&page_size=20&min_hours=10&telescope=Esprit100&status=missing_master"),
            "pager links lose filters"
        );

        let size = page_size_control(20, "latest", "desc", &q);
        assert!(
            size.contains("page=1&min_hours=10&telescope=Esprit100&status=missing_master&page_size="),
            "page-size control loses filters"
        );
        assert_eq!(filter_query_suffix(None, None, StatusFilter::Any), "");
        // A telescope name with a space stays a single, escaped query value.
        assert_eq!(
            filter_query_suffix(None, Some("Esprit 100"), StatusFilter::Any),
            "&telescope=Esprit%20100"
        );
    }

    /// Plans with a TODO section are pinned above the sorted rows, and the
    /// selected direction still orders rows within each group.
    #[test]
    fn todo_plans_are_pinned_to_the_top_in_both_sort_directions() {
        let mut normal_big = record_with_exposure(20.0 * 3600.0, false, false);
        normal_big.object = "NormalBig".to_string();
        let mut todo_small = record_with_exposure(1.0 * 3600.0, false, false);
        todo_small.object = "TodoSmall".to_string();
        todo_small.has_todo = true;
        let mut todo_big = record_with_exposure(10.0 * 3600.0, false, false);
        todo_big.object = "TodoBig".to_string();
        todo_big.has_todo = true;

        let mut records = vec![normal_big, todo_small, todo_big];
        sort_records(&mut records, "total", "desc");
        assert_eq!(
            records.iter().map(|r| r.object.as_str()).collect::<Vec<_>>(),
            vec!["TodoBig", "TodoSmall", "NormalBig"],
            "TODO rows must stay on top and sort descending within the group"
        );
        sort_records(&mut records, "total", "asc");
        assert_eq!(
            records.iter().map(|r| r.object.as_str()).collect::<Vec<_>>(),
            vec!["TodoSmall", "TodoBig", "NormalBig"],
            "TODO rows must stay on top when the direction reverses"
        );
        sort_records(&mut records, "object", "asc");
        assert_eq!(
            records.iter().map(|r| r.object.as_str()).collect::<Vec<_>>(),
            vec!["TodoBig", "TodoSmall", "NormalBig"],
            "the pin must survive every sort column"
        );
    }

    /// The meta line distinguishes the filtered count from the full inventory.
    #[test]
    fn index_page_reports_the_filtered_count_and_the_total() {
        let page = render_index_page("/r", "0.00, 0.00", 7, 300, "now", "", "", "?x", "", "", "", "");
        assert!(page.contains("Objects: 7 of 300"));
        let unfiltered = render_index_page("/r", "0.00, 0.00", 300, 300, "now", "", "", "?x", "", "", "", "");
        assert!(unfiltered.contains("Objects: 300"));
    }

    #[test]
    fn review_index_names_the_empty_case_without_breaking_the_table() {
        let html = render_review_index(&[std::path::PathBuf::from("/nowhere")], &[]);
        assert!(html.contains("No directories containing FITS frames"));
        assert!(html.contains("data-key=\"size\""), "headers still sortable");
    }

    /// The autorepeat throttle is config-driven, so it must reach the page.
    /// Every page carries the same global section bar, with the current
    /// section shown as bold text rather than a link.
    #[test]
    fn global_navbar_appears_on_every_page() {
        let index = render_index_page("/root", "0.00, 0.00", 1, 1, "now", "", "", "?x", "", "", "", "");
        let edit = render_edit_page("scope", "M31", "/p", "plan", "");
        let staging = render_review_index(&[std::path::PathBuf::from("/nowhere")], &[]);
        let review = render_review("/nowhere", 500, None, None, false);
        let reconcile = page_reconcile(&[]);
        for (name, html) in [
            ("index", &index),
            ("edit", &edit),
            ("staging", &staging),
            ("review", &review),
            ("reconcile", &reconcile),
        ] {
            assert!(html.contains("<nav class=\"topnav\">"), "{name} missing navbar");
            assert!(html.contains("Staging</a>") || html.contains("Staging</span>"),
                "{name} missing Staging entry");
            assert!(
                html.contains("href=\"/compendium\"") || html.contains("cur\">Compendium<"),
                "{name} missing Compendium entry"
            );
            assert!(!html.contains("__NAVBAR__"), "{name} navbar placeholder left");
        }
        // The active section is emphasised, not linked.
        assert!(index.contains("<span class=\"cur\">Inventory</span>"));
        assert!(staging.contains("<span class=\"cur\">Staging</span>"));
        assert!(review.contains("<span class=\"cur\">Staging</span>"));
        // The old inline links on the index meta line are gone.
        assert!(
            !index.contains("Refresh scan</a> &middot;"),
            "index meta line still carries inline section links"
        );
    }

    #[test]
    fn review_page_carries_the_configured_autorepeat_throttle() {
        let html = render_review("/data/Astro/CCD/81GT/M42", 500, None, None, false);
        assert!(html.contains("data-repeat=\"500\""), "throttle not injected");
        assert!(html.contains("REPEAT_MS"), "throttle not used by the key handler");
        assert!(!html.contains("__REPEAT__"), "placeholder left unsubstituted");
    }

    /// The staging move flow must scope the telescope dropdown to real
    /// telescope dirs, preselect the source telescope, offer the source-dir
    /// tidy-up checkbox, list every marked file, and send the checkbox state.
    #[test]
    fn review_page_carries_staging_move_controls_and_hints() {
        let html = render_review(
            "/ssd/sync/102CF/M8",
            500,
            Some(&["102CF".to_string(), "81GT".to_string()]),
            Some("102CF"),
            true,
        );
        assert!(html.contains("const TEL_ONLY = [\"102CF\",\"81GT\"];"), "telescope scope missing");
        assert!(html.contains("const SUGGEST_TEL = \"102CF\";"), "telescope preselect missing");
        assert!(html.contains("const IS_STAGING = true;"), "staging flag missing");
        assert!(html.contains("id=\"rmsrc\""), "remove-source-dir checkbox missing");
        assert!(
            html.contains("id=\"rmsrcdel\""),
            "delete-directory checkbox missing from the delete overlay"
        );
        assert!(
            html.contains("remove_src_dir: $(\"rmsrcdel\").checked"),
            "delete apply must send the checkbox state"
        );
        // The checkbox only appears when the delete drains the directory.
        assert!(
            html.contains("o === \"delete\" && sel.length && sel.length === frames.length ? \"\" : \"none\";"),
            "delete-directory checkbox must hide when images would remain"
        );
        assert!(html.contains("remove source directory once move is complete"), "checkbox label missing");
        // The move checkbox only appears when the move drains the directory.
        assert!(
            html.contains("o === \"move\" && sel.length && sel.length === frames.length ? \"\" : \"none\";"),
            "remove-source-dir checkbox must hide when files would remain"
        );
        assert!(html.contains("id=\"filelist\""), "marked-file list missing");
        assert!(html.contains("remove_src_dir:"), "apply must send the checkbox state");
        assert!(html.contains("const telNames = TEL_ONLY && TEL_ONLY.length ? TEL_ONLY : Object.keys(TELPATH);"), "telescope option construction missing");
        // The mapping outranks the remembered destination unless the memory
        // already lies inside the mapped telescope.
        assert!(
            html.contains("const def = (sug && (mem === sug || mem.startsWith(sug + \"/\"))) ? mem"),
            "destination preselect must prefer the mapped telescope"
        );
        // A completed move/delete from staging returns to a fresh staging index
        // after a two-second read of the result; errors keep the user in place.
        assert!(html.contains("setTimeout(() => location.replace(\"/staging?t=\" + Date.now()), 2000);"));
        assert!(html.contains("if (IS_STAGING && rep.deleted && !(rep.errors && rep.errors.length)) backToStaging"));
        assert!(html.contains("if (IS_STAGING && pendingOp === \"move\" && rep.moved && !(rep.errors && rep.errors.length))"));
        // The file list sits after every control in the destination screen.
        let at = |s: &str| html.find(s).unwrap_or(usize::MAX);
        assert!(at("id=\"filelist\"") > at("id=\"btnDstBack\""), "file list must follow the controls");
        // Ordinary review directories get no hints: null disables both.
        let plain = render_review("/data/Astro/CCD/81GT/M42", 500, None, None, false);
        assert!(plain.contains("const TEL_ONLY = null;"), "no scope expected outside staging");
        assert!(plain.contains("const SUGGEST_TEL = null;"), "no preselect expected outside staging");
        assert!(plain.contains("const IS_STAGING = false;"), "staging flag must be false outside staging");
        assert!(!html.contains("__STAGING__") && !plain.contains("__STAGING__"), "placeholder left unsubstituted");
    }

    /// The screen is generic: all four operations and every mark gesture must
    /// be present. Move/Copy/Symlink open a dedicated destination screen with
    /// its own dropdown, create-directory controls, destination stats, and a
    /// confirm button; the bar itself must not carry a destination dropdown.
    #[test]
    fn review_page_binds_the_mark_keys_and_all_four_operations() {
        let html = render_review("/ssd/sync/Pier/Jacoby1", 500, None, None, false);
        for fn_name in ["toggleMark", "markAll", "unmarkAll", "invertMarks", "setOp"] {
            assert!(html.contains(fn_name), "{fn_name} missing");
        }
        // U unmarks everything; the old N binding and the hint line are gone.
        assert!(
            html.contains("case \"u\": case \"U\": unmarkAll(); break;"),
            "U must unmark all"
        );
        assert!(!html.contains("case \"n\":"), "the N binding must be removed");
        assert!(!html.contains("id=\"hint\""), "the hint line must be removed");
        // Every remaining keybind is displayed on a button: the vim aliases
        // and G (Summary) are gone, and no case is duplicated.
        for gone in ["case \"l\":", "case \"L\":", "case \"h\":", "case \"H\":", "case \"g\":", "case \"G\":"] {
            assert!(!html.contains(gone), "undisplayed keybind remains: {gone}");
        }
        let mut n_m = 0;
        let mut at = 0;
        while let Some(p) = html[at..].find("case \"m\":") {
            n_m += 1;
            at += p + 1;
        }
        assert_eq!(n_m, 1, "the M case must appear exactly once");
        for op in ["move", "copy", "symlink", "delete"] {
            assert!(
                html.contains(&format!("data-op=\"{op}\"")),
                "{op} action button missing"
            );
        }
        assert!(html.contains("id=\"dstscreen\""), "destination screen missing");
        assert!(html.contains("id=\"tel\""), "telescope dropdown missing");
        assert!(html.contains("id=\"dstinfo\""), "destination info panel missing");
        assert!(html.contains("id=\"btnConfirm\""), "confirm button missing");
        assert!(
            html.contains("id=\"tel\"") && html.contains("id=\"btnNew\""),
            "create-directory controls missing"
        );
        // One picker only: the destination is chosen by drilling dropdowns
        // (telescope select + cascading #drill chain fed by /review/subdirs),
        // and the create call posts the slash-joined drill path as the name.
        assert!(
            html.contains("id=\"drill\"") && html.contains("/review/subdirs") && html.contains("renderDrill"),
            "drill-down dropdowns missing"
        );
        assert!(
            html.contains("[...DRILL, leaf].filter(Boolean).join(\"/\")"),
            "create must send the drilled path"
        );
        for gone in ["id=\"dest\"", "id=\"dstpath\"", "id=\"btnGo\"", "id=\"newtel\"", "id=\"btnNewOpen\""] {
            assert!(!html.contains(gone), "second destination picker remains: {gone}");
        }
        assert!(html.contains("Existing files"), "destination file count missing");
        assert!(html.contains("Duplicate file names"), "duplicate-name report missing");
        assert!(html.contains("/review/destinfo"), "destinfo endpoint missing");
        assert!(!html.contains("to <select"), "the bar must not carry a destination dropdown");
        assert!(html.contains("Confirm") && html.contains("OP_LABEL") && html.contains("sel.length"),
            "confirmation must state the operation and the quantity");
        assert!(html.contains("/review/apply"), "apply endpoint missing");
        // Progress bar: client polls /review/progress while an apply is open.
        assert!(html.contains("function startProgress(el)"), "progress bar helper missing");
        assert!(html.contains("fetch(\"/review/progress\")"), "progress polling missing");
        assert!(html.contains("const stopProg = startProgress($(\"dstresult\"));"),
            "move/copy apply must show progress");
        assert!(html.contains("const stopProg = startProgress($(\"result\"));"),
            "delete apply must show progress");
        assert!(html.contains(".probar { height: 100%;"), "progress bar CSS missing");
        assert!(html.contains("data-dir=\"/ssd/sync/Pier/Jacoby1\""), "dir not injected");
    }

    /// The stage image is framed in the colour of the filter it was shot
    /// through. The map must cover every filter letter, the fallback must be
    /// DSLR gray, and the frame must be applied when the current frame changes.
    #[test]
    fn review_page_frames_the_image_in_the_filter_colour() {
        let html = render_review("/ssd/sync/Pier/SAI3", 500, None, None, false);
        for (needle, label) in [
            ("\"SII\": \"#A020F0\"", "SII purple"),
            ("\"Ha\": \"#FF3030\"", "Ha red"),
            ("\"OIII\": \"#00E5CC\"", "OIII blue-green"),
            ("\"Luminance\": \"#FFFFFF\"", "Luminance white"),
            ("\"Red\": \"#FFB000\"", "Red yellow-red"),
            ("\"Green\": \"#30C050\"", "Green green"),
            ("\"Blue\": \"#3070FF\"", "Blue blue"),
        ] {
            assert!(html.contains(needle), "{label} missing from the border map");
        }
        assert!(
            html.contains("FILTER_BORDER[f.filter] || \"#808080\""),
            "no-filter frames must fall back to DSLR gray"
        );
        assert!(
            html.contains("$(\"img\").style.border = \"4px solid \" + borderFor(f);"),
            "border must be applied on every frame change"
        );
    }

    /// Every button wears one uniform style: no per-class overrides at all,
    /// not even for the selected operation — `active` is an unstyled JS hook.
    #[test]
    fn review_page_gives_every_button_one_uniform_style() {
        let html = render_review("/ssd/sync/Pier/SAI3", 500, None, None, false);
        assert!(
            html.contains("button { padding: 6px 14px; background: #333;"),
            "the single base button style must set the shared background"
        );
        // No per-class button restyling survives in the review page's own
        // CSS (the shared theme's `button.danger` rule stays for the index
        // page, but the review screen must never use that class). The one
        // allowed exception is the red Delete button, asserted below.
        for banned in [
            "button.plain { background",
            ".opbtn { background",
            ".opbtn.danger",
            ".opbtn.active",
        ] {
            assert!(!html.contains(banned), "per-class button styling remains: {banned}");
        }
        assert!(
            html.contains("#btnApply, #btnConfirm { background: #8b2635; }"),
            "the destructive Apply/Confirm buttons must read red"
        );
        assert!(
            !html.contains(".opbtn[data-op=\"delete\"]"),
            "the Delete operation button must stay uniform #333"
        );
        assert!(!html.contains("opbtn danger"), "Delete must not carry a danger style");
        assert!(!html.contains("class=\"danger\""), "no button may use the danger class");
        assert!(!html.contains("className = \"danger\""), "no JS may set the danger class");
    }

    /// The bottom bar carries mouse-driven navigation: previous/next arrows,
    /// mark-and-advance, and a toggle that must NOT advance the slideshow.
    #[test]
    fn review_page_has_a_mouse_navigation_bar() {
        let html = render_review("/ssd/sync/Pier/SAI3", 500, None, None, false);
        assert!(html.contains("id=\"nav\""), "bottom navigation bar missing");
        for id in ["btnPrev", "btnNext", "btnMarkNext", "btnToggle"] {
            assert!(html.contains(&format!("id=\"{id}\"")), "{id} missing");
            assert!(
                html.contains(&format!("$(\"{id}\").addEventListener(\"click\"")),
                "{id} not wired to a click handler"
            );
        }
        // The toggle must not move the slideshow: its body must not advance.
        let start = html.find("function toggleMarkStay").expect("toggleMarkStay missing");
        let body = &html[start..html.find("function markAll").expect("markAll after toggleMarkStay")];
        assert!(!body.contains("i++"), "toggle must not advance to the next frame");
        // The bulk-mark buttons live in the bottom bar, between the toggle
        // and Next, and the Summary button is gone (G still opens it).
        let nav = &html[html.find("<div id=\"nav\">").expect("nav bar")..];
        let order = ["btnHome", "btnPrev", "btnMarkNext", "btnToggle", "btnAll", "btnNone", "btnInv", "btnNext", "btnEnd"];
        let mut at = 0;
        for id in order {
            let p = nav
                .find(&format!("id=\"{id}\""))
                .unwrap_or_else(|| panic!("{id} missing from the nav bar"));
            assert!(p > at, "{id} must come after the previous nav button");
            at = p;
        }
        assert!(!html.contains("btnSummary"), "the Summary button must be removed");
        // The toggle has its own shortcut, `M`, and both mark buttons state
        // their shortcut in the label.
        assert!(
            html.contains("case \"m\": case \"M\": toggleMarkStay(); break;"),
            "M must toggle the mark without advancing"
        );
        assert!(
            html.contains(">Mark + Next (Space)<") && html.contains(">Toggle mark (M)<"),
            "mark buttons must show their shortcuts in the label"
        );
        // Arrows are disabled at the ends of the sequence, on every repaint.
        assert!(
            html.contains("$(\"btnPrev\").disabled = i === 0;")
                && html.contains("$(\"btnNext\").disabled = i >= frames.length - 1;"),
            "arrows must be disabled at the ends"
        );
        // Home/End jump to the ends of the sequence, by button and by key.
        assert!(
            html.contains("$(\"btnHome\").addEventListener(\"click\", () => { if (i !== 0) { i = 0; show(); } });")
                && html.contains("i = last; show();"),
            "Home/End buttons must jump to the ends"
        );
        assert!(
            html.contains("case \"Home\":") && html.contains("case \"End\":"),
            "Home/End keys must jump too"
        );
    }

    /// Every interactive control on the review page carries a hover tooltip
    /// (`title`) explaining its purpose, including the dynamically created
    /// "Create directory" button.
    #[test]
    fn review_page_explains_every_control_on_hover() {
        let html = render_review("/ssd/sync/Pier/SAI3", 500, None, None, false);
        for tag in ["<button", "<select", "<input"] {
            for (n, chunk) in html.match_indices(tag) {
                let _ = n;
                let Some(gt) = chunk.find('>') else { continue };
                let open_tag = &chunk[..gt];
                // Only the page's own controls, not anything in the shared
                // theme or a stray mention inside the script text.
                assert!(
                    open_tag.contains("title=") || open_tag.contains("title ="),
                    "{tag} without a hover tooltip: {open_tag}"
                );
            }
        }
    }

    /// Sorting is star-aware by default: the dropdown leads with the star
    /// tail, and the client-side default comparator uses `star_signal`.
    /// The dropdown offers exactly the two kept sorts, and median runs
    /// faintest-first.
    #[test]
    fn review_page_sorts_by_stars_by_default() {
        let html = render_review("/ssd/sync/Pier/SAI3", 500, None, None, false);
        assert!(html.contains("value=\"star\""), "star sort option missing");
        assert!(html.contains("value=\"med\""), "median sort option missing");
        for gone in ["value=\"frac\"", "value=\"sig\"", "value=\"q\""] {
            assert!(
                !html.contains(gone),
                "sort option {gone} should have been removed"
            );
        }
        assert!(
            html.contains("b.star_signal - a.star_signal"),
            "the default client sort must be the star tail"
        );
        assert!(
            html.contains("a.median - b.median"),
            "median sort must run faintest-first"
        );
    }

    /// The top bar is centered like the bottom one; the badge shows the
    /// total marked count, hides itself at zero, and sits at the end of the
    /// bar. The current frame's MARKED/UNMARKED label and the yellow meta
    /// line live on the file-name line.
    #[test]
    fn review_page_badge_counts_marks_and_meta_shows_frame_status() {
        let html = render_review("/ssd/sync/Pier/SAI3", 500, None, None, false);
        assert!(
            html.contains("justify-content: center; flex-wrap: wrap; z-index: 5;"),
            "the top bar must be centered like the bottom bar"
        );
        // Count badge, hidden when nothing is marked, last child of the bar.
        assert!(
            html.contains("b.textContent = n + \" marked\";")
                && html.contains("b.style.display = n ? \"\" : \"none\";"),
            "the badge must count marks and hide at zero"
        );
        let bar = &html[..html.find("<div id=\"stage\">").expect("stage")];
        let badge_at = bar.find("id=\"badge\"").expect("badge in the bar");
        let sort_at = bar.find("id=\"sort\"").expect("sort in the bar");
        assert!(badge_at > sort_at, "the badge must sit at the end of the bar");
        // Per-frame status on the meta line, yellow when marked.
        assert!(
            html.contains("st.textContent = m ? \"MARKED\" : \"UNMARKED\";")
                && html.contains("$(\"meta\").style.color = m ? \"#FFD700\" : \"\";"),
            "the meta line must label the frame status and turn yellow when marked"
        );
        assert!(
            html.contains("<span id=\\\"mstat\\\"></span>"),
            "the meta line must carry the status span"
        );
    }

    /// Marked files wear a yellow ring around the filter-colour frame. It is
    /// driven from `setBadge`, so every mark change repaints it.
    /// Applying must survive an empty selection and a non-JSON error body:
    /// a stale armed button once POSTed zero files and surfaced the server's
    /// plain-text "nothing to do" as a raw SyntaxError.
    #[test]
    fn review_page_apply_survives_empty_selection_and_text_errors() {
        let html = render_review("/ssd/sync/Pier/SAI3", 500, None, None, false);
        assert!(
            html.contains("if (!sel.length) { renderSummary(); return; }"),
            "apply must refuse an empty selection"
        );
        // Both apply paths read the body as text and fall back to showing it.
        assert_eq!(
            html.matches("const txt = await r.text();").count(),
            2,
            "both apply paths must parse responses text-safely"
        );
        assert!(
            html.contains("errors: [txt ||"),
            "non-JSON bodies must surface as ordinary errors"
        );
        // After a successful apply the summary is restated, which disarms
        // and disables the button when nothing is left marked.
        assert!(
            html.contains("renderSummary();\n  "),
            "apply must restate the summary after success"
        );
    }

    #[test]
    fn review_page_frames_marked_files_with_a_yellow_outer_border() {
        let html = render_review("/ssd/sync/Pier/SAI3", 500, None, None, false);
        assert!(
            html.contains("$(\"img\").style.outline = m ? \"3px solid #FFD700\" : \"none\";"),
            "marked files must get a yellow ring around the filter border"
        );
    }
}

/// One submitted object on the visual-reconciliation grid (`/reconcile`).
pub struct ReconcileEntry {
    /// Registry key, `telescope/object`.
    pub key: String,
    /// Ready-made `/edit/<tel>/<name>` href (segments pre-encoded).
    pub edit_href: String,
    pub slug: String,
    pub title: String,
    /// ISO-ish publish/submit date for the caption (already trimmed).
    pub date: String,
    /// Server path that streams the local master JPEG.
    pub master_src: String,
    /// Server path that streams the downloaded AstroBin snapshot.
    pub ab_src: String,
    pub has_master: bool,
    pub has_ab: bool,
}

/// Visual reconciliation grid: local master next to the AstroBin snapshot
/// for every registered image, so matches can be audited at a glance.
pub fn page_reconcile(entries: &[ReconcileEntry]) -> String {
    let cards: String = entries
        .iter()
        .map(|e| {
            let master = if e.has_master {
                format!(
                    "<a href=\"{}\" target=\"_blank\" rel=\"noopener\"><img loading=\"lazy\" src=\"{}\" alt=\"local master\"></a>",
                    html_escape(&e.master_src), html_escape(&e.master_src)
                )
            } else {
                "<div class=\"missing\">no local master</div>".to_string()
            };
            let ab = if e.has_ab {
                format!(
                    "<a href=\"{}\" target=\"_blank\" rel=\"noopener\"><img loading=\"lazy\" src=\"{}\" alt=\"astrobin snapshot\"></a>",
                    html_escape(&e.ab_src), html_escape(&e.ab_src)
                )
            } else {
                "<div class=\"missing\">no snapshot</div>".to_string()
            };
            format!(
                concat!(
                    "<div class=\"card\" data-text=\"{}\">\n",
                    "<div class=\"head\"><a href=\"{}\">{}</a><span class=\"date\">{}</span></div>\n",
                    "<div class=\"pair\"><div class=\"pane\">{}</div><div class=\"pane\">{}</div></div>\n",
                    "<div class=\"cap\"><a href=\"https://app.astrobin.com/i/{}\" target=\"_blank\" rel=\"noopener\">{}</a> &middot; {}</div>\n",
                    "</div>"
                ),
                html_escape(&format!("{} {} {}", e.key, e.title, e.slug)),
                html_escape(&e.edit_href),
                html_escape(&e.key),
                html_escape(&e.date),
                master,
                ab,
                html_escape(&e.slug),
                html_escape(&e.slug),
                html_escape(&e.title),
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let navbar = render_navbar("reconcile");
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Reconcile — AstroBin vs local masters</title>
<style>
{CSS}
.grid {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(560px, 1fr)); gap: 14px; }}
.card {{ background: var(--panel); border: 1px solid var(--border); border-radius: 10px; padding: 10px; }}
.card .head {{ display: flex; justify-content: space-between; font-size: 14px; margin-bottom: 6px; }}
.card .head a {{ color: var(--accent); text-decoration: none; font-weight: 600; }}
.card .date {{ color: var(--muted); font-size: 12px; }}
.pair {{ display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }}
.pane {{ background: #000; border-radius: 6px; overflow: hidden; min-height: 120px;
        display: flex; align-items: center; justify-content: center; }}
.pane img {{ width: 100%; height: 210px; object-fit: contain; display: block; cursor: zoom-in; }}
.missing {{ color: var(--muted); font-size: 12px; padding: 2em .5em; text-align: center; }}
.cap {{ color: var(--muted); font-size: 12px; margin-top: 6px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
.cap a {{ color: var(--accent-2); text-decoration: none; }}
#filter {{ width: 100%; max-width: 30em; padding: .5em .8em; margin: 0 0 1em;
          background: var(--panel); color: var(--text); border: 1px solid var(--border); border-radius: 8px; }}
</style>
</head>
<body>
{navbar}
<h1>Visual reconcile</h1>
<p class="meta">{count} registered images — local master (left) vs AstroBin snapshot (right). Click an image for full size.</p>
<input id="filter" type="search" placeholder="filter by object, title, or slug…" autocomplete="off">
<div class="grid">
{cards}
</div>
<script>
"use strict";
(function () {{
  const input = document.getElementById("filter");
  const cards = Array.from(document.querySelectorAll(".card"));
  input.addEventListener("input", () => {{
    const q = input.value.trim().toLowerCase();
    for (const c of cards) c.style.display = !q || c.dataset.text.toLowerCase().includes(q) ? "" : "none";
  }});
}})();
</script>
</body>
</html>"#,
        count = entries.len(),
    )
}

#[cfg(test)]
mod reconcile_tests {
    use super::*;

    fn entry(key: &str, has_master: bool, has_ab: bool) -> ReconcileEntry {
        ReconcileEntry {
            key: key.into(),
            edit_href: format!("/edit/{key}"),
            slug: "abc123".into(),
            title: "Test & <nebula>".into(),
            date: "2026-01-02".into(),
            master_src: format!("/masterimg/{key}"),
            ab_src: "/abthumb/abc123".into(),
            has_master,
            has_ab,
        }
    }

    #[test]
    fn reconcile_pairs_local_and_astrobin_images() {
        let html = page_reconcile(&[entry("8RC/M42", true, true)]);
        assert!(html.contains("src=\"/masterimg/8RC/M42\""), "missing master img");
        assert!(html.contains("src=\"/abthumb/abc123\""), "missing snapshot img");
        assert!(html.contains("loading=\"lazy\""));
        assert!(html.contains("cur\">Reconcile<"), "navbar marks section");
    }

    #[test]
    fn reconcile_shows_placeholders_for_missing_files() {
        let html = page_reconcile(&[entry("8RC/M42", false, false)]);
        assert!(html.contains("no local master"));
        assert!(html.contains("no snapshot"));
        assert!(!html.contains("<img"), "placeholders must not render img tags");
    }

    #[test]
    fn reconcile_escapes_titles() {
        let html = page_reconcile(&[entry("8RC/M42", true, true)]);
        assert!(html.contains("Test &amp; &lt;nebula&gt;"));
    }
}

#[cfg(test)]
mod back_link_tests {
    use super::*;
    use crate::submit::Preflight;

    fn pf() -> Preflight {
        Preflight {
            node: true,
            puppeteer: true,
            script: true,
            cdp_open: true,
            chrome_running: false,
            pi: true,
            brave_key: true,
        }
    }

    fn rec() -> ObjectRecord {
        use crate::traverse::FilterStats;
        use std::collections::BTreeMap;
        let mut filters = BTreeMap::new();
        filters.insert("L".to_string(), FilterStats { count: 1, seconds: 300.0, durations: BTreeMap::new() });
        ObjectRecord {
            telescope: "10RC".into(),
            object: "M42".into(),
            path: std::path::PathBuf::from("/data/Astro/CCD/10RC/M42"),
            filters,
            cr2cr3_count: 0,
            latest: None,
            has_project: false,
            has_final: true,
            size_bytes: 0,
            final_images: Vec::new(),
            plan: None,
            has_todo: false,
            plan_mtime: None,
            transit: None,
            transit_sort: 0.0,
        }
    }

    fn render(back_url: Option<&str>) -> String {
        let rec = rec();
        render_submit_preview(&rec, "M42", &[], &pf(), None, None, None, None, None, None, back_url, None)
    }

    /// Back must be a single plain navigation. history.back() was wrong: the
    /// 303 self-redirects (chrome, description, regenerate) stack same-page
    /// history entries, so the first click landed on another submit page.
    #[test]
    fn back_without_referer_links_to_inventory_and_never_uses_history() {
        let html = render(None);
        assert!(html.contains("<a href=\"/\" class=\"cancel\">← Back</a>"));
        assert!(!html.contains("history.back"));
    }

    #[test]
    fn back_with_referer_preserves_the_inventory_view() {
        let html = render(Some("/?status=missing"));
        assert!(html.contains("href=\"/?status=missing\""));
        assert!(!html.contains("history.back"));
    }
}
