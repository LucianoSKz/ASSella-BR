//! The Rust port of `src/utils/cef_store_injector.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::Value;

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

fn py_repr_str(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::new();
    out.push(quote);
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if c != ' ' && (c.is_control() || c.is_whitespace()) => {
                let cp = c as u32;
                if cp < 0x100 {
                    out.push_str(&format!("\\x{cp:02x}"));
                } else if cp < 0x10000 {
                    out.push_str(&format!("\\u{cp:04x}"));
                } else {
                    out.push_str(&format!("\\U{cp:08x}"));
                }
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

fn py_str(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Null => "None".to_string(),
        Value::Number(n) => n.to_string(),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(py_repr).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(map) => {
            if let Some(items) = map.get("$tuple").and_then(Value::as_array) {
                let parts: Vec<String> = items.iter().map(py_repr).collect();
                return format!(
                    "({}{})",
                    parts.join(", "),
                    if parts.len() == 1 { "," } else { "" }
                );
            }
            if let Some(pairs) = map.get("$dict").and_then(Value::as_array) {
                let parts: Vec<String> = pairs
                    .iter()
                    .filter_map(Value::as_array)
                    .filter(|p| p.len() == 2)
                    .map(|p| format!("{}: {}", py_repr(&p[0]), py_repr(&p[1])))
                    .collect();
                return format!("{{{}}}", parts.join(", "));
            }
            let parts: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("{}: {}", py_repr_str(k), py_repr(v)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(s) => py_repr_str(s),
        other => py_str(other),
    }
}

/// Port of `_extract_appid` (`src/utils/cef_store_injector.py:28`).
pub fn _extract_appid(url: Value) -> Result<String, String> {
    let text = match url {
        Value::String(text) if !text.is_empty() => text,
        _ => return Ok(String::new()),
    };
    let path = urllib_path(&text);
    let pattern = Regex::new(r"^/app/(\p{Nd}+)").map_err(|error| error.to_string())?;
    Ok(pattern
        .captures(&path)
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default())
}

fn is_whatwg_c0_or_space(c: char) -> bool {
    c <= '\u{20}'
}

/// Python `urllib.parse.urlsplit` path component for a string URL.
fn urllib_path(raw: &str) -> String {
    let mut url: String = raw
        .trim_start_matches(is_whatwg_c0_or_space)
        .chars()
        .filter(|c| !matches!(c, '\t' | '\r' | '\n'))
        .collect();
    let bytes = url.as_bytes();
    if let Some(idx) = url.find(':')
        && idx > 0
        && bytes[0].is_ascii_alphabetic()
        && url[..idx]
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    {
        url = url[idx + 1..].to_string();
    }
    if url.starts_with("//") {
        let rest = &url[2..];
        let delim = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        url = rest[delim..].to_string();
    }
    if let Some(idx) = url.find('#') {
        url.truncate(idx);
    }
    if let Some(idx) = url.find('?') {
        url.truncate(idx);
    }
    url
}

const INJECT_SCRIPT: &str = r########"(function() {
  try {
    var ASSELLA_ADD_TAG = "ASSELLA_ADD:";
    var ASSELLA_REFETCH_TAG = "ASSELLA_REFETCH:";
    var BASE_BLUE_BG = 'rgba(103, 193, 245, 0.2)';
    var BASE_BLUE_HOVER_BG = 'linear-gradient(-60deg, #417a9b 5%, #67c1f5 95%)';
    var TEXT_COLOR = '#67c1f5';
    var TEXT_HOVER_COLOR = '#ffffff';

    function getState() {
      if (!window.__assellaStoreState) {
        window.__assellaStoreState = {
          appId: '',
          label: 'Add to at0-m',
          tooltip: 'Add game to at0-m library',
          actionTag: ASSELLA_ADD_TAG,
          clickLabel: 'Adding...',
          locked: false
        };
      }
      return window.__assellaStoreState;
    }

    function makeButton(text, tag, clickLabel, disabled, isWishlistStyle) {
      var S = getState();
      var b = document.createElement('button');
      b.type = 'button';
      b.className = 'btnv6_blue_hoverfade btn_medium queue_btn_inactive';
      b.setAttribute('data-assella-action', tag || ASSELLA_ADD_TAG);
      b.setAttribute('role', 'button');
      b.tabIndex = 0;
      var tip = S.tooltip || 'Add game to at0-m library';
      b.title = tip;
      b.setAttribute('aria-label', tip);

      var span = document.createElement('span');
      span.textContent = text;
      span.style.cssText = isWishlistStyle
        ? 'display:flex;align-items:center;justify-content:center;width:100%;height:100%;box-sizing:border-box;padding:0 16px;background:transparent;color:' + TEXT_COLOR + ';border-radius:2px;font-family:"Motiva Sans",Arial,sans-serif;font-size:14px;font-weight:500;white-space:nowrap;'
        : 'display:block;background:transparent;color:' + TEXT_COLOR + ';border-radius:2px;font-family:"Motiva Sans",Arial,sans-serif;font-size:15px;line-height:30px;padding:0 15px;box-sizing:border-box;white-space:nowrap;text-align:center;';

      b.style.cssText = isWishlistStyle
        ? 'width:100%;height:36px;display:flex;align-items:center;justify-content:center;background:' + BASE_BLUE_BG + ';border:none;border-radius:2px;padding:1px;box-sizing:border-box;cursor:' + (disabled ? 'default;' : 'pointer;') + 'opacity:' + (disabled ? '0.7;' : '1;') + 'text-decoration:none;'
        : 'display:inline-block;background:' + BASE_BLUE_BG + ';border:none;border-radius:2px;padding:1px;box-sizing:border-box;cursor:' + (disabled ? 'default;' : 'pointer;') + 'opacity:' + (disabled ? '0.7;' : '1;') + 'text-decoration:none;';

      b.appendChild(span);
      b.onclick = function(e) {
        e.stopPropagation();
        e.preventDefault();
        if (b.disabled) return;
        var cur = getState();
        span.textContent = cur.clickLabel || 'Adding...';
        b.style.opacity = '0.7';
        b.disabled = true;
        console.log(cur.actionTag + cur.appId);
      };
      b.onmouseenter = function() { if (!b.disabled) { b.style.background = BASE_BLUE_HOVER_BG; span.style.color = TEXT_HOVER_COLOR; } };
      b.onmouseleave = function() { if (!b.disabled) { b.style.background = BASE_BLUE_BG; span.style.color = TEXT_COLOR; } };
      if (disabled) {
        b.disabled = true;
      }
      return b;
    }

    function findExisting() {
      var all = document.querySelectorAll('#assella-purchase-slot, [data-assella-appid]');
      for (var i = 1; i < all.length; i++) all[i].remove();
      return all[0] || null;
    }

    function updateExisting(existing) {
      if (!existing) return false;
      var S = getState();
      if (existing.getAttribute('data-assella-appid') !== S.appId) return false;
      var btn = existing.querySelector('button[data-assella-action]');
      if (btn) {
        btn.setAttribute('data-assella-action', S.actionTag);
        var span = btn.querySelector('span');
        if (span) span.textContent = S.label;
        else btn.textContent = S.label;
        btn.title = S.tooltip || '';
        btn.style.opacity = S.locked ? '0.7' : '1';
        btn.style.cursor = S.locked ? 'default' : 'pointer';
        btn.disabled = !!S.locked;
      }
      return true;
    }

    function createWrapper(isWishlistStyle) {
      var S = getState();
      var w = document.createElement('div');
      w.id = 'assella-purchase-slot';
      w.setAttribute('data-assella-appid', S.appId);
      if (isWishlistStyle) {
        w.style.cssText = 'width:100%;grid-column:1 / -1;display:flex;flex-direction:column;gap:4px;box-sizing:border-box;';
      } else {
        w.className = 'queue_control_button queue_btn_assella';
        w.style.cssText = 'flex-grow:0;display:inline-block;margin-right:4px;';
      }
      w.appendChild(makeButton(S.label, S.actionTag, S.clickLabel, S.locked, isWishlistStyle));
      return w;
    }

    function injectNearWishlist() {
      var q = document.getElementById('queueActionsCtn');
      if (!q || q.offsetHeight === 0) return false;
      var w = createWrapper(false);
      var follow = document.getElementById('add_to_wishlist_area') || q.firstElementChild;
      if (follow && follow.parentElement === q) q.insertBefore(w, follow.nextSibling);
      else q.appendChild(w);
      return true;
    }

    function injectReactPurchaseRow() {
      var ft = document.getElementById('FeatureTarget_purchase-options');
      if (!ft || ft.offsetHeight === 0) return false;
      var target = ft.querySelector('.StoreSalePriceWidgetContainer, [class*="StoreSalePriceWidgetContainer"], button[title*="Cart" i], button[aria-label*="cart" i]');
      if (!target || !target.parentElement) return false;
      target.parentElement.insertBefore(createWrapper(false), target);
      return true;
    }

    function injectOldSteamAction() {
      var area = document.querySelector('.game_purchase_action');
      if (!area || area.offsetHeight === 0) return false;
      var w = createWrapper(false);
      if (area.firstChild) area.insertBefore(w, area.firstChild);
      else area.appendChild(w);
      return true;
    }

    function injectBigPictureInterest() {
      var interest = document.getElementById('FeatureTarget_interest-buttons');
      if (!interest || interest.offsetHeight === 0) return false;
      interest.appendChild(createWrapper(true));
      return true;
    }

    function injectOtherSiteInfo() {
      var headerRow = document.querySelector('.apphub_OtherSiteInfo');
      if (!headerRow || headerRow.offsetHeight === 0) return false;
      headerRow.appendChild(createWrapper(false));
      return true;
    }

    function hasForeignUranWrapper() {
      var u = document.getElementById('Uran-btns');
      return !!(u && !u.hasAttribute('data-assella-appid'));
    }

    function removeAssellaWrappers() {
      var s = document.querySelectorAll('#assella-purchase-slot, [data-assella-appid]');
      for (var i = 0; i < s.length; i++) s[i].remove();
    }

    function injectFromState() {
      var S = getState();
      if (!S.appId) return;
      if (hasForeignUranWrapper()) {
        removeAssellaWrappers();
        return;
      }
      var existing = findExisting();
      if (existing) {
        if (updateExisting(existing)) return;
        existing.remove();
      }
      if (injectNearWishlist()) return;
      if (injectReactPurchaseRow()) return;
      if (injectOldSteamAction()) return;
      if (injectBigPictureInterest()) return;
      if (injectOtherSiteInfo()) return;
    }

    window.__assellaInjectFromState = injectFromState;
    if (!window.__assellaObserverInstalled) {
      var observeRoot = document.documentElement || document.body;
      if (observeRoot) {
        window.__assellaObserverInstalled = true;
        var mo = new MutationObserver(function() {
          if (!window.__assellaStoreState || !window.__assellaStoreState.appId) return;
          if (hasForeignUranWrapper()) {
            removeAssellaWrappers();
            return;
          }
          var cur = findExisting();
          if (!cur) window.__assellaInjectFromState();
          else updateExisting(cur);
        });
        mo.observe(observeRoot, { childList: true, subtree: true });
      }
    }
    injectFromState();
  } catch(err) {
    try { console.log('ASSELLA-STORE: error ' + err); } catch(e){}
  }
})();"########;

/// Port of `_build_inject_script` (`src/utils/cef_store_injector.py:33`).
pub fn _build_inject_script() -> Result<String, String> {
    Ok(INJECT_SCRIPT.to_string())
}
