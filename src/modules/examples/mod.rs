use laravel::http::{Request, Response};
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_kit::page::SaolaPage;
use serde_json::{Value, json};

use crate::modules::{LOCALES, Locale, seo};

/// Small full-page demos built from saola-ui: `/examples` lists them.
pub struct Examples;

/// slug, icon, (title, summary) in English and Vietnamese. Each slug has a view `web.modules.examples.<slug>`.
const PAGES: [(&str, &str, [&str; 2], [&str; 2]); 6] = [
    (
        "lamson",
        "sparkles",
        [
            "Lam Son AI home",
            "A product landing page: hero, features, FAQ and footer (in Vietnamese).",
        ],
        [
            "Trang chủ Lam Sơn AI",
            "Trang giới thiệu sản phẩm: phần mở đầu, tính năng, hỏi đáp và chân trang.",
        ],
    ),
    (
        "music",
        "play",
        ["Music library", "Album shelves, a track list and a mini player."],
        ["Thư viện nhạc", "Kệ album, danh sách bài và thanh đang phát."],
    ),
    (
        "chat",
        "message",
        [
            "Assistant chat",
            "Messages, a code block, a typing indicator and a composer.",
        ],
        ["Chat với trợ lý", "Tin nhắn, khối mã, chỉ báo đang gõ và ô soạn."],
    ),
    (
        "dashboard",
        "panel-left",
        ["Dashboard", "Key figures and an invoice table."],
        ["Bảng điều khiển", "Các chỉ số chính và bảng hóa đơn."],
    ),
    (
        "pricing",
        "bag",
        ["Pricing", "Plan cards and common questions."],
        ["Bảng giá", "Thẻ gói dịch vụ và câu hỏi thường gặp."],
    ),
    (
        "settings",
        "settings",
        ["Settings", "Profile form, switches and a slider."],
        ["Cài đặt", "Biểu mẫu hồ sơ, công tắc và thanh trượt."],
    ),
];

impl SaolaModule for Examples {
    fn name(&self) -> &'static str {
        "examples"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if !ctx.is("web") {
            return;
        }
        for locale in LOCALES {
            ctx.get(&format!("{}/examples", locale.path), move |request: Request| {
                render(locale, None, request)
            })
            .name(&format!("{}examples.index", locale.route))
            .page("web.modules.examples.index");
            for (slug, ..) in PAGES {
                ctx.get(&format!("{}/examples/{slug}", locale.path), move |request: Request| {
                    render(locale, Some(slug), request)
                })
                .name(&format!("{}examples.{slug}", locale.route))
                .page(match slug {
                    "lamson" => "web.modules.examples.lamson",
                    "music" => "web.modules.examples.music",
                    "chat" => "web.modules.examples.chat",
                    "dashboard" => "web.modules.examples.dashboard",
                    "pricing" => "web.modules.examples.pricing",
                    _ => "web.modules.examples.settings",
                });
            }
        }
    }
}

async fn render(locale: Locale, slug: Option<&'static str>, request: Request) -> laravel::Result<Response> {
    let vi = locale.code == "vi";
    let pages: Vec<Value> = PAGES
        .iter()
        .map(|(slug, icon, en, vi_text)| {
            let [title, summary] = if vi { vi_text } else { en };
            json!({ "slug": slug, "icon": icon, "title": title, "summary": summary })
        })
        .collect();
    let current = pages
        .iter()
        .find(|p| Some(p["slug"].as_str().unwrap_or_default()) == slug);
    let title = current
        .and_then(|p| p["title"].as_str())
        .unwrap_or(if vi { "Trang mẫu" } else { "Examples" })
        .to_owned();
    let view = format!("web.modules.examples.{}", slug.unwrap_or("index"));
    let suffix = slug
        .map(|s| format!("/examples/{s}"))
        .unwrap_or_else(|| "/examples".to_owned());
    let data = json!({
        "heading": title,
        "pages": pages,
        "demo": slug.map(demo).unwrap_or(Value::Null),
        "seo": seo(&locale, &suffix),
    });
    Ok(SaolaPage::new("web", &view, data)
        .title(format!("{title} — Saola"))
        .locale(locale.code)
        .site(locale.site())
        .respond(&request)
        .await)
}

/// Sample content of one demo.
fn demo(slug: &str) -> Value {
    match slug {
        "lamson" => serde_json::from_str(include_str!("lamson.json")).expect("lamson.json is valid"),
        "music" => json!({
            "albums": [
                { "title": "Night Drive", "artist": "The Saolas" },
                { "title": "Annamite", "artist": "Truong Son" },
                { "title": "Monsoon", "artist": "Linh Lan" },
                { "title": "Paper Boats", "artist": "Hoai An" },
                { "title": "First Light", "artist": "Binh Minh" },
                { "title": "Low Tide", "artist": "Bien Xanh" },
            ],
            "artists": ["The Saolas", "Truong Son", "Linh Lan", "Hoai An"],
            "tracks": [
                { "title": "Headlights", "artist": "The Saolas", "time": "3:12" },
                { "title": "Empty Highway", "artist": "The Saolas", "time": "4:05" },
                { "title": "Rain on Glass", "artist": "Linh Lan", "time": "2:58" },
                { "title": "Ridge Line", "artist": "Truong Son", "time": "3:41" },
            ],
        }),
        "dashboard" => json!({
            "stats": [
                { "label": "Revenue", "value": "128.4M", "hint": "+12% this month", "tone": "success" },
                { "label": "Customers", "value": "1,284", "hint": "+48 this week", "tone": "success" },
                { "label": "Open invoices", "value": "17", "hint": "4 overdue", "tone": "error" },
            ],
            "invoices": [
                { "id": "INV-1042", "customer": "Gomee", "amount": "12.000.000 đ", "status": "Paid" },
                { "id": "INV-1041", "customer": "Linh Lan Studio", "amount": "4.500.000 đ", "status": "Overdue" },
                { "id": "INV-1040", "customer": "Truong Son Co.", "amount": "8.200.000 đ", "status": "Paid" },
                { "id": "INV-1039", "customer": "Binh Minh Cafe", "amount": "1.900.000 đ", "status": "Draft" },
            ],
        }),
        "pricing" => json!({
            "plans": [
                { "name": "Free", "price": "0 đ", "note": "For trying things out", "features": ["1 project", "Community support"], "best": false },
                { "name": "Pro", "price": "299.000 đ", "note": "Per month", "features": ["Unlimited projects", "Native builds", "Email support"], "best": true },
                { "name": "Team", "price": "990.000 đ", "note": "Per month", "features": ["Everything in Pro", "Roles and permissions", "Priority support"], "best": false },
            ],
            "faqs": [
                { "q": "Can I change plans later?", "a": "Yes. The new price applies from the next billing period." },
                { "q": "Is there a free trial?", "a": "The Free plan has no time limit." },
            ],
        }),
        _ => json!({}),
    }
}
