const CHROME_HTML_TMPL: &str = include_str!("../ui/chrome.html");
const CHROME_CSS: &str = include_str!("../ui/chrome.css");
const CHROME_JS: &str = include_str!("../ui/chrome.js");

const POPUP_HTML_TMPL: &str = include_str!("../ui/popup.html");
const POPUP_CSS: &str = include_str!("../ui/popup.css");
const POPUP_JS: &str = include_str!("../ui/popup.js");

pub fn chrome_document() -> String {
    CHROME_HTML_TMPL
        .replace("/*__CHROME_CSS__*/", CHROME_CSS)
        .replace("/*__CHROME_JS__*/", CHROME_JS)
}

pub fn popup_document() -> String {
    POPUP_HTML_TMPL
        .replace("/*__POPUP_CSS__*/", POPUP_CSS)
        .replace("/*__POPUP_JS__*/", POPUP_JS)
}
