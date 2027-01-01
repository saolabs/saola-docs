use std::sync::LazyLock;

use serde::Serialize;
use serde_json::Value;

use crate::modules::docs::content::{fold_search, highlight_lines};

/// Specs of the installed `saola-ui`, joined by `build.rs`: `{"<group>": {"<Name>": <spec>}}`.
static SPECS: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/saola-ui.json"))).expect("saola-ui specs")
});

#[derive(Clone, Serialize)]
pub struct PropDoc {
    pub name: String,
    pub ty: String,
    pub default: String,
}

/// Components an entry covers: `Menu & MenuItem` is two.
fn parts(entry: &'static str) -> impl Iterator<Item = &'static str> {
    entry.split(" & ")
}

/// Props, events and slots of an entry. The second component of a pair writes its own as `MenuItem.label`.
fn documented(group: &str, entry: &'static str) -> (Vec<PropDoc>, String, String) {
    let (mut props, mut events, mut slots) = (Vec::new(), Vec::new(), Vec::new());
    for (i, component) in parts(entry).enumerate() {
        let spec = &SPECS[group][component];
        let list = |field: &str| spec[field].as_object().into_iter().flatten();
        let label = |name: &str| {
            if i == 0 {
                name.to_owned()
            } else {
                format!("{component}.{name}")
            }
        };
        props.extend(list("props").map(|(name, prop)| PropDoc {
            name: label(name),
            ty: prop_type(prop),
            default: prop_default(prop),
        }));
        events.extend(list("events").map(|(name, event)| match event["payload"].as_str() {
            Some(payload) => format!("{} ({payload})", label(name)),
            None => label(name),
        }));
        slots.extend(list("slots").map(|(name, _)| label(name)));
    }
    (props, events.join(", "), slots.join(", "))
}

fn prop_type(prop: &Value) -> String {
    if let Some(values) = prop["values"].as_array() {
        return values.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" | ");
    }
    if let Some(keys) = prop["keys"].as_object() {
        return format!(
            "{{ {} }}",
            keys.keys().map(String::as_str).collect::<Vec<_>>().join(", ")
        );
    }
    let ty = prop["type"].as_str().unwrap_or_default();
    match (prop["min"].as_f64(), prop["max"].as_f64()) {
        _ if ty == "space" => "none | xs | sm | md | lg | xl | number".to_owned(),
        (Some(min), Some(max)) => format!("{ty} ({min}–{max})"),
        (Some(min), None) => format!("{ty} (≥ {min})"),
        _ => ty.to_owned(),
    }
}

/// Same rule as `COMPONENTS.md` of `saola-ui`: no default means required, unless the spec says otherwise.
fn prop_default(prop: &Value) -> String {
    match &prop["default"] {
        Value::Null if prop["optional"] != true && prop["required"] != false => "required".to_owned(),
        Value::Null => "—".to_owned(),
        Value::String(text) => format!("'{text}'"),
        other => other.to_string(),
    }
}

fn slugify_id(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut prev_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentDoc {
    pub id: String,
    pub name: &'static str,
    pub import_path: String,
    pub description: String,
    pub props: Vec<PropDoc>,
    pub events: String,
    pub slots: String,
    pub code: String,
    pub code_lines: Vec<Vec<Value>>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiGroup {
    pub slug: &'static str,
    pub title: String,
    pub summary: String,
    pub import_line: String,
    pub import_lines: Vec<Vec<Value>>,
    pub count: usize,
    pub components: Vec<ComponentDoc>,
}

#[derive(Clone, Serialize)]
pub struct UiGroupNav {
    pub slug: &'static str,
    pub title: String,
    pub count: usize,
}

struct GroupDef {
    slug: &'static str,
    title_en: &'static str,
    title_vi: &'static str,
    summary_en: &'static str,
    summary_vi: &'static str,
    import_line: &'static str,
    components: &'static [CompDef],
}

struct CompDef {
    name: &'static str,
    desc_en: &'static str,
    desc_vi: &'static str,
    code: &'static str,
}

impl GroupDef {
    fn count(&self) -> usize {
        self.components.iter().flat_map(|c| parts(c.name)).count()
    }
}

fn pick(locale: &str, en: &str, vi: &str) -> String {
    if locale == "vi" { vi.to_owned() } else { en.to_owned() }
}

fn build_group(locale: &str, def: &GroupDef) -> UiGroup {
    let components = def
        .components
        .iter()
        .map(|c| {
            let (props, events, slots) = documented(def.slug, c.name);
            let import = parts(c.name).collect::<Vec<_>>().join(", ");
            ComponentDoc {
                id: slugify_id(c.name),
                name: c.name,
                import_path: if import == c.name {
                    format!("saolaui::{}::{import}", def.slug)
                } else {
                    format!("saolaui::{}::{{ {import} }}", def.slug)
                },
                description: pick(locale, c.desc_en, c.desc_vi),
                props,
                events,
                slots,
                code: c.code.to_owned(),
                code_lines: highlight_lines("sao", c.code),
            }
        })
        .collect::<Vec<_>>();

    UiGroup {
        slug: def.slug,
        title: pick(locale, def.title_en, def.title_vi),
        summary: pick(locale, def.summary_en, def.summary_vi),
        import_line: def.import_line.to_owned(),
        import_lines: highlight_lines("sao", def.import_line),
        count: def.count(),
        components,
    }
}

pub fn group_slugs() -> Vec<&'static str> {
    GROUPS.iter().map(|g| g.slug).collect()
}

pub fn groups(locale: &str) -> Vec<UiGroupNav> {
    GROUPS
        .iter()
        .map(|g| UiGroupNav {
            slug: g.slug,
            title: pick(locale, g.title_en, g.title_vi),
            count: g.count(),
        })
        .collect()
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiSearchEntry {
    pub id: String,
    pub name: &'static str,
    pub group_slug: &'static str,
    pub group_title: String,
    pub description: String,
    pub haystack: String,
}

pub fn search_index(locale: &str) -> Vec<UiSearchEntry> {
    let mut entries = Vec::new();
    for g in GROUPS {
        let group_title = pick(locale, g.title_en, g.title_vi);
        for c in g.components {
            let desc = pick(locale, c.desc_en, c.desc_vi);
            let prop_names: Vec<String> = documented(g.slug, c.name).0.into_iter().map(|p| p.name).collect();
            let raw = format!("{} {} {} {}", c.name, group_title, desc, prop_names.join(" "));
            let haystack = format!("{} {}", raw.to_lowercase(), fold_search(&raw));
            entries.push(UiSearchEntry {
                id: slugify_id(c.name),
                name: c.name,
                group_slug: g.slug,
                group_title: group_title.clone(),
                description: desc,
                haystack,
            });
        }
    }
    entries
}

pub fn find_group(locale: &str, slug: &str) -> Option<UiGroup> {
    GROUPS.iter().find(|g| g.slug == slug).map(|g| build_group(locale, g))
}

const GROUPS: &[GroupDef] = &[
    GroupDef {
        slug: "foundation",
        title_en: "Foundation",
        title_vi: "Nền tảng (Foundation)",
        summary_en: "Theme tokens, surfaces, typography, vector icons, lazy images, user avatars and embedded web pages.",
        summary_vi: "Hệ thống màu Theme, Surface, kiểu chữ, icon vector, ảnh tải lười, ảnh đại diện và trang web nhúng.",
        import_line: "@use saolaui::{ Theme, Surface, Text, Strong, Em, Icon, Image, Avatar, WebView }",
        components: &[
            CompDef {
                name: "Theme",
                desc_en: "Generates the full OKLCH color palette and typography tokens for light, dark, and contrast schemes.",
                desc_vi: "Sinh toàn bộ bảng màu OKLCH và token kiểu chữ cho chế độ sáng, tối và tương phản cao.",
                code: "<Theme seed=\"#f04e00\" mode=\"system\" surface=\"neutral\">\n    @useBlock('content')\n</Theme>",
            },
            CompDef {
                name: "Surface",
                desc_en: "Themed container with material finish, elevation, border, corner shape, and token padding.",
                desc_vi: "Khung chứa chuẩn theo Theme hỗ trợ chất liệu nền, độ nổi, viền, bo góc và khoảng đệm.",
                code: "<Surface tone=\"surfaceContainerLow\" shape=\"lg\" :border=\"true\" padding=\"md\">\n    <Text variant=\"titleMedium\">System status: Operational</Text>\n</Surface>",
            },
            CompDef {
                name: "Text",
                desc_en: "Typography primitive mapped cleanly to Web CSS, SwiftUI Text, and Compose Text styles.",
                desc_vi: "Thành phần văn bản chuẩn ánh xạ đồng nhất sang CSS, SwiftUI Text và Compose Text.",
                code: "<Text variant=\"titleMedium\" weight=\"bold\" color=\"primary\">\n    One view. Every screen.\n</Text>",
            },
            CompDef {
                name: "Strong",
                desc_en: "Inline emphasized bold text span compatible with rich text trees on Web and native.",
                desc_vi: "Đoạn nhấn mạnh chữ đậm nội tuyến hoạt động đồng nhất trên Web và cây rich-text native.",
                code: "<Text>Compiled directly with <Strong>rust-saoc</Strong>.</Text>",
            },
            CompDef {
                name: "Em",
                desc_en: "Inline italic emphasis span inside Text blocks.",
                desc_vi: "Đoạn nhấn nghiêng nội tuyến bên trong khối Text.",
                code: "<Text>No <Em>WebView</Em> required.</Text>",
            },
            CompDef {
                name: "Icon",
                desc_en: "Vector icon from the library's own set, drawn as inline SVG, a SwiftUI path or a Compose vector.",
                desc_vi: "Biểu tượng vector từ bộ riêng của thư viện, vẽ bằng SVG trên web, path của SwiftUI hoặc vector của Compose.",
                code: "<Icon name=\"saola-mark\" :size=\"24\" :filled=\"true\" :weight=\"0\" color=\"primary\" />",
            },
            CompDef {
                name: "Image",
                desc_en: "Cross-platform image with aspect ratio, object-fit, corner shape, placeholder, and lazy loading.",
                desc_vi: "Hiển thị hình ảnh đa nền tảng kèm tỷ lệ khung, chế độ fit, bo góc và tải lười.",
                code: "<Image src=\"/images/preview.png\" alt=\"Preview\" :ratio=\"1.77\" shape=\"md\" fit=\"cover\" />",
            },
            CompDef {
                name: "Avatar",
                desc_en: "Circular user avatar showing an image URL with automatic initials fallback when empty.",
                desc_vi: "Ảnh đại diện hình tròn tự hiển thị chữ viết tắt từ tên khi chưa có URL ảnh.",
                code: "<Avatar name=\"Saola Lab\" :size=\"40\" />",
            },
            CompDef {
                name: "WebView",
                desc_en: "Shows a web page inside the screen. Give it a full https:// address.",
                desc_vi: "Hiện một trang web ngay trong màn hình. Cần địa chỉ đầy đủ, bắt đầu bằng https://.",
                code: "<WebView url=\"https://example.com\" title=\"Example\" height=\"200\" @load(setReady(true)) @error(setFailed(true)) />",
            },
        ],
    },
    GroupDef {
        slug: "layout",
        title_en: "Layout",
        title_vi: "Bố cục (Layout)",
        summary_en: "Adaptive application shell (Scaffold), stacks, rows, responsive grids, cards, accordions, carousels, and scrolling.",
        summary_vi: "Khung ứng dụng thích ứng Scaffold, bố cục Row/Stack/Grid, thẻ Card, Accordion, Carousel và cuộn.",
        import_line: "@use saolaui::{ Scaffold, ScrollView, Box, Row, Stack, Grid, Card, ListGroup, Accordion, Carousel, Divider, Spacer, Hero, Footer }",
        components: &[
            CompDef {
                name: "Scaffold",
                desc_en: "Adaptive root shell switching cleanly between wide desktop header/rail (>=900px) and mobile topBar + bottomBar + drawer.",
                desc_vi: "Khung gốc tự chuyển đổi giữa header/rail desktop (>=900px) và topBar + bottomBar + drawer trên mobile.",
                code: "<Scaffold :drawerOpen=\"drawerOpen\" @drawerClose(setDrawerOpen(false))>\n    <header #slot=\"header\">...</header>\n    <TopAppBar #slot=\"topBar\" title=\"App\" />\n    <NavBar #slot=\"bottomBar\">...</NavBar>\n    <ScrollView fill=\"true\">@useBlock('content')</ScrollView>\n</Scaffold>",
            },
            CompDef {
                name: "ScrollView",
                desc_en: "Scroll container supporting fill expansion, spacing tokens, and pull-to-refresh.",
                desc_vi: "Vùng cuộn chuẩn hỗ trợ fill, khoảng cách token và sự kiện kéo làm mới.",
                code: "<ScrollView fill=\"true\" padding=\"md\" gap=\"sm\">\n    @useBlock('content')\n</ScrollView>",
            },
            CompDef {
                name: "Box",
                desc_en: "Styled generic container supporting padding, border, elevation, and material background.",
                desc_vi: "Khối chứa đa năng hỗ trợ đệm, viền, độ nổi và nền theo chất liệu.",
                code: "<Box padding=\"md\" shape=\"md\" :border=\"true\">\n    <Text>Box content</Text>\n</Box>",
            },
            CompDef {
                name: "Row",
                desc_en: "Horizontal flex layout container with cross-platform gap, alignment, justification, and wrapping.",
                desc_vi: "Bố cục hàng ngang đồng bộ khoảng cách, căn lề và phân bố khoảng trống.",
                code: "<Row gap=\"sm\" align=\"center\" justify=\"between\">\n    <Text weight=\"semibold\">Build Status</Text>\n    <Badge label=\"Ready\" tone=\"primary\" />\n</Row>",
            },
            CompDef {
                name: "Stack",
                desc_en: "Vertical column layout container with spacing and alignment props.",
                desc_vi: "Bố cục cột dọc với thuộc tính căn lề và khoảng cách token.",
                code: "<Stack gap=\"md\" padding=\"md\">\n    <Text variant=\"titleMedium\">Line one</Text>\n    <Text color=\"onSurfaceVariant\">Line two</Text>\n</Stack>",
            },
            CompDef {
                name: "Grid",
                desc_en: "Responsive multi-column grid adapting automatically from a minimum item width.",
                desc_vi: "Lưới tự chia số cột dựa theo bề rộng tối thiểu của mỗi mục.",
                code: "<Grid :minItemWidth=\"220\" gap=\"md\">\n    <Card title=\"Web\" variant=\"outlined\" />\n    <Card title=\"iOS & Android\" variant=\"outlined\" />\n</Grid>",
            },
            CompDef {
                name: "Card",
                desc_en: "Structured card surface with title, subtitle, semantic tone tint, header/footer slots, and three material variants.",
                desc_vi: "Thẻ nội dung có sẵn tiêu đề, phụ đề, sắc thái tone, slot header/footer và ba kiểu hiển thị elevated/filled/outlined.",
                code: "<Card title=\"Native Target\" subtitle=\"Zero WebView overhead\" variant=\"outlined\" tone=\"primary\">\n    <Text variant=\"bodySmall\">Compiled to SwiftUI & Jetpack Compose.</Text>\n</Card>",
            },
            CompDef {
                name: "ListGroup",
                desc_en: "Inset grouped list container (iOS Settings / Files style) with optional header title, trailing action slot, and collapsible chevron.",
                desc_vi: "Nhóm danh sách bo góc đồng bộ (kiểu iOS Settings / Files) hỗ trợ tiêu đề, slot trailing và thu gọn/mở rộng.",
                code: "<ListGroup title=\"Workspace\" :collapsible=\"true\" :open=\"open\" @toggle(setOpen(!open))>\n    <Button #slot=\"trailing\" variant=\"text\" size=\"sm\">Edit</Button>\n    <ListItem icon=\"folder\" headline=\"Documents\" />\n    <Divider inset=\"md\" />\n    <ListItem icon=\"sparkles\" headline=\"Agents\" />\n</ListGroup>",
            },
            CompDef {
                name: "Accordion",
                desc_en: "Collapsible section header and body with interactive toggle event.",
                desc_vi: "Khối thu gọn/mở rộng nội dung kèm sự kiện toggle.",
                code: "<Accordion title=\"Compiler output targets\" :open=\"accOpen\" @toggle(setAccOpen(!accOpen))>\n    <Text>MiniJinja SSR, Vite JS, SwiftUI and Jetpack Compose.</Text>\n</Accordion>",
            },
            CompDef {
                name: "Carousel",
                desc_en: "Horizontal snap-scrolling gallery strip for cards and media items.",
                desc_vi: "Băng cuộn ngang hỗ trợ snap cho bộ sưu tập thẻ và ảnh.",
                code: "<Carousel gap=\"md\" :snap=\"true\">\n    <Card title=\"Step 1\" variant=\"filled\" />\n    <Card title=\"Step 2\" variant=\"filled\" />\n</Carousel>",
            },
            CompDef {
                name: "Divider",
                desc_en: "Horizontal or vertical hairline separator supporting insets and custom thickness.",
                desc_vi: "Đường kẻ phân cách ngang hoặc dọc với tùy chọn thụt lề và độ dày.",
                code: "<Divider inset=\"none\" :thickness=\"1\" />",
            },
            CompDef {
                name: "Spacer",
                desc_en: "Fixed-size token gap spacer for fine alignment inside rows or stacks.",
                desc_vi: "Khoảng trống theo kích thước token dùng để giãn cách trong Row hoặc Stack.",
                code: "<Spacer size=\"lg\" />",
            },
            CompDef {
                name: "Hero",
                desc_en: "Page opening block: eyebrow, large title, subtitle and actions.",
                desc_vi: "Khối mở đầu trang: dòng dẫn, tiêu đề lớn, mô tả và nút hành động.",
                code: "<Hero title=\"Write once\" subtitle=\"Web and native from one source\">\n    <Button>Get started</Button>\n</Hero>",
            },
            CompDef {
                name: "Footer",
                desc_en: "Site footer with free content and a closing note.",
                desc_vi: "Chân trang với nội dung tự do và dòng ghi chú cuối.",
                code: "<Footer note=\"© 2026 Saola\">\n    <Link to=\"web.home\">Home</Link>\n</Footer>",
            },
        ],
    },
    GroupDef {
        slug: "actions",
        title_en: "Actions",
        title_vi: "Hành động (Actions)",
        summary_en: "Interactive buttons across six variants, icon buttons, floating action buttons, filter chips, and named-route links.",
        summary_vi: "Nút bấm 6 biến thể, nút icon, nút nổi FAB, chip chọn lọc và liên kết theo tên route.",
        import_line: "@use saolaui::{ Button, IconButton, Fab, Chip, Link }",
        components: &[
            CompDef {
                name: "Button",
                desc_en: "Primary action button with 6 visual variants, 3 sizes, leading/trailing icons, loading spinner, and press feedback.",
                desc_vi: "Nút bấm chính hỗ trợ 6 biến thể hiển thị, 3 kích thước, icon đầu/cuối và trạng thái loading.",
                code: "<Button variant=\"filled\" icon=\"plus\" @click(submit())>Create Project</Button>\n<Button variant=\"outlined\" size=\"sm\">Cancel</Button>",
            },
            CompDef {
                name: "IconButton",
                desc_en: "Compact accessible icon trigger with standard, filled, tonal, outlined, and Liquid Glass variants.",
                desc_vi: "Nút icon nhỏ gọn đạt chuẩn truy cập với 5 biến thể standard, filled, tonal, outlined và glass (kính lỏng).",
                code: "<IconButton icon=\"settings\" label=\"Settings\" variant=\"glass\" @click(openSettings()) />",
            },
            CompDef {
                name: "Fab",
                desc_en: "Floating Action Button for primary screen creation flows, supporting filled and Liquid Glass styles.",
                desc_vi: "Nút hành động nổi (Floating Action Button) cho thao tác tạo mới chính, hỗ trợ kiểu filled và glass.",
                code: "<Fab icon=\"plus\" label=\"New task\" size=\"md\" variant=\"glass\" @click(createTask()) />",
            },
            CompDef {
                name: "Chip",
                desc_en: "Selectable filter or tag pill with optional icon and disabled state.",
                desc_vi: "Thẻ chọn lọc hoặc gắn nhãn trạng thái có thể bật/tắt kèm icon.",
                code: "<Chip label=\"SwiftUI\" icon=\"sparkles\" :selected=\"chipA\" @click(setChipA(!chipA)) />",
            },
            CompDef {
                name: "Link",
                desc_en: "Named-route link adhering to Saola URL rules without hardcoding internal paths.",
                desc_vi: "Liên kết theo tên route tuân thủ luật URL của Saola, không viết cứng đường dẫn.",
                code: "<Link to=\"web.docs.show\" :params=\"{ slug: 'introduction' }\">Read documentation</Link>",
            },
        ],
    },
    GroupDef {
        slug: "inputs",
        title_en: "Inputs",
        title_vi: "Nhập liệu (Inputs)",
        summary_en: "Cross-platform form fields, search bars, toggles, radios, sliders, pickers, and segmented controls.",
        summary_vi: "Các trường nhập liệu biểu mẫu, thanh tìm kiếm, nút gạt, thanh trượt, bộ chọn ngày và thanh phân đoạn.",
        import_line: "@use saolaui::{ TextField, SearchField, Checkbox, Radio, Switch, Slider, Select, SelectOption, Segment, SegmentItem, DatePicker }",
        components: &[
            CompDef {
                name: "TextField",
                desc_en: "Single-line or multiline input with label, validation error text, and keyboard type hints.",
                desc_vi: "Ô nhập liệu đơn dòng hoặc đa dòng hỗ trợ nhãn, thông báo lỗi và kiểu bàn phím.",
                code: "<TextField label=\"Project Name\" placeholder=\"Enter name\" :value=\"name\" @input(setName($event)) />",
            },
            CompDef {
                name: "SearchField",
                desc_en: "Search bar with clear action, pill or rounded shape, optional trailing slot, and live input/submit events.",
                desc_vi: "Ô tìm kiếm tích hợp kính lúp, kiểu dáng pill/rounded, slot trailing tùy chọn và sự kiện input/submit.",
                code: "<SearchField shape=\"pill\" placeholder=\"Search components...\" @input(setQuery($event)) />",
            },
            CompDef {
                name: "Checkbox",
                desc_en: "Accessible checkbox mapped cleanly to native OS controls.",
                desc_vi: "Ô đánh dấu lựa chọn đồng bộ giao diện bản địa trên từng hệ điều hành.",
                code: "<Checkbox :checked=\"agreed\" label=\"Accept MIT license\" @change(setAgreed(!agreed)) />",
            },
            CompDef {
                name: "Radio",
                desc_en: "Mutually exclusive option radio button.",
                desc_vi: "Nút chọn đơn (Radio button) cho các tùy chọn loại trừ lẫn nhau.",
                code: "<Radio :checked=\"tier === 0\" label=\"SSR + Hydration\" @select(setTier(0)) />",
            },
            CompDef {
                name: "Switch",
                desc_en: "On/off toggle switch rendered with native Switch/Toggle semantics.",
                desc_vi: "Công tắc bật/tắt sử dụng thành phần Switch/Toggle chuẩn OS.",
                code: "<Switch :checked=\"autoSync\" label=\"Auto-sync language\" @change(setAutoSync(!autoSync)) />",
            },
            CompDef {
                name: "Slider",
                desc_en: "Continuous or stepped range slider.",
                desc_vi: "Thanh kéo giá trị theo bước min/max/step.",
                code: "<Slider :value=\"volume\" :min=\"0\" :max=\"100\" :step=\"4\" @change(setVolume($event)) />",
            },
            CompDef {
                name: "Select & SelectOption",
                desc_en: "Platform-adaptive select picker populated by SelectOption items.",
                desc_vi: "Menu chọn danh sách với các mục SelectOption bên trong.",
                code: "<Select label=\"Target Engine\">\n    <SelectOption value=\"swiftui\" label=\"SwiftUI (iOS & macOS)\" :selected=\"true\" />\n    <SelectOption value=\"compose\" label=\"Jetpack Compose (Android)\" />\n</Select>",
            },
            CompDef {
                name: "Segment & SegmentItem",
                desc_en: "Segmented tab bar control pairing SegmentItem triggers.",
                desc_vi: "Thanh chọn phân đoạn nhiều lựa chọn ngang hàng qua các SegmentItem.",
                code: "<Segment>\n    <SegmentItem label=\"Web\" :selected=\"seg === 0\" @click(setSeg(0)) />\n    <SegmentItem label=\"Native\" :selected=\"seg === 1\" @click(setSeg(1)) />\n</Segment>",
            },
            CompDef {
                name: "DatePicker",
                desc_en: "Date or time input mapped to OS pickers on iOS, Android, and Web.",
                desc_vi: "Bộ chọn ngày hoặc giờ dùng trình chọn chuẩn của hệ điều hành.",
                code: "<DatePicker mode=\"date\" label=\"Release date\" value=\"2026-12-20\" />",
            },
        ],
    },
    GroupDef {
        slug: "navigation",
        title_en: "Navigation",
        title_vi: "Điều hướng (Navigation)",
        summary_en: "Top app bars, bottom navigation bars, desktop side rails, nav items, breadcrumb trails, tabs and pagination.",
        summary_vi: "Thanh tiêu đề ứng dụng, thanh tab dưới, thanh điều hướng bên desktop breadcrumb, tab và phân trang.",
        import_line: "@use saolaui::{ TopAppBar, NavBar, NavRail, NavItem, Shortcut, Breadcrumbs, Breadcrumb, Tabs, TabItem, Pagination }",
        components: &[
            CompDef {
                name: "TopAppBar",
                desc_en: "Mobile/compact top header with leading menu/back button, title, optional subtitle, and trailing actions.",
                desc_vi: "Thanh tiêu đề phía trên cho mobile/compact hỗ trợ nút dẫn đầu, tiêu đề, phụ đề tùy chọn và hành động cuối.",
                code: "<TopAppBar title=\"Workspace\" subtitle=\"Synced\" size=\"small\">\n    <IconButton #slot=\"leading\" variant=\"glass\" icon=\"menu\" label=\"Menu\" />\n    <IconButton #slot=\"trailing\" variant=\"glass\" icon=\"search\" label=\"Search\" />\n</TopAppBar>",
            },
            CompDef {
                name: "NavBar",
                desc_en: "Bottom navigation bar housing primary top-level NavItem destinations on narrow viewports.",
                desc_vi: "Thanh tab điều hướng phía dưới chứa các NavItem chính trên màn hình hẹp.",
                code: "<NavBar variant=\"standard\">\n    <NavItem icon=\"home\" label=\"Home\" :active=\"true\" to=\"web.home\" />\n    <NavItem icon=\"book\" label=\"Docs\" to=\"web.docs.show\" :params=\"{ slug: 'introduction' }\" />\n</NavBar>",
            },
            CompDef {
                name: "NavRail",
                desc_en: "Vertical desktop/tablet navigation rail with header, item stack, and footer slots.",
                desc_vi: "Thanh điều hướng dọc bên trái cho desktop/tablet gồm slot header, giữa và footer.",
                code: "<NavRail>\n    <Icon #slot=\"header\" name=\"saola-mark\" :size=\"22\" />\n    <NavItem icon=\"home\" label=\"Home\" :active=\"true\" to=\"web.home\" />\n</NavRail>",
            },
            CompDef {
                name: "NavItem",
                desc_en: "Unified destination item compatible with both NavBar and NavRail, supporting badges and route params.",
                desc_vi: "Mục đích điều hướng dùng chung cho cả NavBar và NavRail, hỗ trợ badge thông báo và route params.",
                code: "<NavItem icon=\"sparkles\" label=\"Saola UI\" :active=\"true\" badge=\"79\" to=\"web.ui.show\" :params=\"{ group: 'foundation' }\" />",
            },
            CompDef {
                name: "Shortcut",
                desc_en: "Round icon tile with a label underneath, for the shortcuts on a home screen.",
                desc_vi: "Ô tròn chứa icon, nhãn bên dưới: lối tắt trên trang chủ.",
                code: "<Shortcut icon=\"palette\" label=\"Design\" tone=\"accent\" />",
            },
            CompDef {
                name: "Breadcrumbs & Breadcrumb",
                desc_en: "Hierarchical location trail with clickable parent nodes and current indicator.",
                desc_vi: "Chuỗi đường dẫn phân cấp giúp người dùng quay lại cấp cha dễ dàng.",
                code: "<Breadcrumbs>\n    <Breadcrumb label=\"Saola UI\" />\n    <Breadcrumb label=\"Navigation\" :current=\"true\" />\n</Breadcrumbs>",
            },
            CompDef {
                name: "Tabs & TabItem",
                desc_en: "Underlined tab strip that switches between views on the same page; scrolls horizontally when narrow.",
                desc_vi: "Dải tab gạch chân để đổi nội dung trên cùng một trang; cuộn ngang khi hẹp.",
                code: "<Tabs>\n    <TabItem label=\"Overview\" :selected=\"tab === 0\" @click(setTab(0)) />\n    <TabItem label=\"Builds\" count=\"12\" :selected=\"tab === 1\" @click(setTab(1)) />\n</Tabs>",
            },
            CompDef {
                name: "Pagination",
                desc_en: "Previous / next pager with the current page out of the total.",
                desc_vi: "Phân trang trước/sau kèm trang hiện tại trên tổng số.",
                code: "<Pagination :page=\"page\" :pages=\"5\" @change(setPage($event)) />",
            },
        ],
    },
    GroupDef {
        slug: "data",
        title_en: "Data Display",
        title_vi: "Hiển thị Dữ liệu (Data)",
        summary_en: "List rows, section headers, status badges, media covers, ratings, drag-reorder lists, swipe-to-act rows and key figures.",
        summary_vi: "Dòng danh sách, tiêu đề nhóm, huy hiệu, ảnh bìa, đánh giá sao, kéo thả sắp xếp vuốt thao tác và ô chỉ số.",
        import_line: "@use saolaui::{ ListItem, SectionHeader, Badge, Cover, Rating, ReorderList, ReorderItem, SwipeItem, SwipeAction, Stat, MediaCard, MiniPlayer, Table, TableRow, TableCell }",
        components: &[
            CompDef {
                name: "ListItem",
                desc_en: "Versatile list row with headline, supporting text, icon, and custom leading/trailing slots.",
                desc_vi: "Dòng danh sách chuẩn với tiêu đề chính, mô tả phụ, icon và slot đầu/cuối tùy biến.",
                code: "<ListItem headline=\"iOS & macOS Build\" supporting=\"Compiled cleanly with SwiftUI\" icon=\"check-circle\">\n    <Badge #slot=\"trailing\" label=\"Ready\" tone=\"primary\" />\n</ListItem>",
            },
            CompDef {
                name: "SectionHeader",
                desc_en: "Section title header with optional subtitle, drill-down chevron, collapsible toggle, and trailing action slot.",
                desc_vi: "Tiêu đề phân nhóm danh sách kèm phụ đề, mũi tên điều hướng, chế độ thu gọn và slot trailing.",
                code: "<SectionHeader title=\"Recent Builds\" subtitle=\"Last 24 hours\" :chevron=\"true\" />",
            },
            CompDef {
                name: "Badge",
                desc_en: "Compact status indicator badge in primary, neutral, or error tone.",
                desc_vi: "Nhãn trạng thái nhỏ gọn với ba sắc thái primary, neutral và error.",
                code: "<Badge label=\"v0.6\" tone=\"primary\" />\n<Badge label=\"Beta\" tone=\"neutral\" />",
            },
            CompDef {
                name: "Cover",
                desc_en: "Rich media/banner card combining backdrop color or image with title and subtitle.",
                desc_vi: "Thẻ bìa nổi bật kết hợp ảnh/màu nền cùng tiêu đề và phụ đề.",
                code: "<Cover title=\"Saola Ecosystem\" subtitle=\"Write once, ship native\" color=\"#f04e00\" />",
            },
            CompDef {
                name: "Rating",
                desc_en: "Star rating summary with score and optional review count.",
                desc_vi: "Hiển thị điểm đánh giá sao kèm tổng số lượt bình chọn.",
                code: "<Rating value=\"4.9\" count=\"128\" />",
            },
            CompDef {
                name: "ReorderList & ReorderItem",
                desc_en: "Drag-and-drop reorderable list emitting unified reorder indices on Web and native.",
                desc_vi: "Danh sách hỗ trợ kéo thả thay đổi thứ tự đồng bộ giữa Web và native.",
                code: "<ReorderList @reorder(moveItem($event))>\n    <ReorderItem><ListItem headline=\"First item\" icon=\"grip\" /></ReorderItem>\n    <ReorderItem><ListItem headline=\"Second item\" icon=\"grip\" /></ReorderItem>\n</ReorderList>",
            },
            CompDef {
                name: "SwipeItem & SwipeAction",
                desc_en: "Swipe-to-reveal row exposing primary, danger, or neutral contextual actions.",
                desc_vi: "Dòng dữ liệu hỗ trợ vuốt ngang để mở các nút thao tác ngữ cảnh.",
                code: "<SwipeItem>\n    <ListItem headline=\"Draft release notes\" />\n    <SwipeAction #slot=\"actions\" label=\"Archive\" icon=\"archive\" tone=\"neutral\" />\n    <SwipeAction #slot=\"actions\" label=\"Delete\" icon=\"trash\" tone=\"danger\" />\n</SwipeItem>",
            },
            CompDef {
                name: "Stat",
                desc_en: "One key figure with its label and an optional hint.",
                desc_vi: "Một con số chính kèm nhãn và dòng ghi chú tùy chọn.",
                code: "<Stat label=\"Builds\" value=\"128\" hint=\"+12 this week\" tone=\"success\" />",
            },
            CompDef {
                name: "MediaCard",
                desc_en: "Artwork card with vertical, hero, or horizontal variants, eyebrow label, title, subtitle, and footer slot.",
                desc_vi: "Thẻ nội dung kèm ảnh hỗ trợ kiểu vertical, hero hoặc horizontal, dòng dẫn eyebrow, tiêu đề, phụ đề và slot footer.",
                code: "<MediaCard eyebrow=\"Featured\" title=\"Night Drive\" subtitle=\"Saola Band\" variant=\"vertical\" @click(open()) />",
            },
            CompDef {
                name: "MiniPlayer",
                desc_en: "Now-playing bar with artwork, play or pause, next and a progress line.",
                desc_vi: "Thanh đang phát: bìa, phát hoặc dừng, bài kế và vạch tiến độ.",
                code: "<MiniPlayer title=\"Night Drive\" subtitle=\"Saola Band\" :progress=\"40\" @toggle(toggle()) />",
            },
            CompDef {
                name: "Table",
                desc_en: "Data table built from TableRow and TableCell; columns share the width equally.",
                desc_vi: "Bảng dữ liệu ghép từ TableRow và TableCell; các cột chia đều bề ngang.",
                code: "<Table label=\"Invoices\">\n    <TableRow :header=\"true\"><TableCell text=\"Plan\" /><TableCell text=\"Price\" align=\"end\" /></TableRow>\n    <TableRow><TableCell text=\"Pro\" /><TableCell text=\"299.000 đ\" align=\"end\" /></TableRow>\n</Table>",
            },
            CompDef {
                name: "TableRow",
                desc_en: "One row of a Table.",
                desc_vi: "Một hàng của Table.",
                code: "<TableRow :selected=\"true\" @click(pick())><TableCell text=\"Pro\" /></TableRow>",
            },
            CompDef {
                name: "TableCell",
                desc_en: "One cell, with plain text or any content.",
                desc_vi: "Một ô, chứa chữ hoặc nội dung bất kỳ.",
                code: "<TableCell text=\"299.000 đ\" align=\"end\" />",
            },
        ],
    },
    GroupDef {
        slug: "feedback",
        title_en: "Feedback",
        title_vi: "Phản hồi (Feedback)",
        summary_en: "Determinate and indeterminate progress bars, circular spinners, loading skeletons, inline banners and empty states.",
        summary_vi: "Thanh tiến trình, vòng xoay tải khung xương giữ chỗ (Skeleton), thông báo trong trang và màn trống.",
        import_line: "@use saolaui::{ Spinner, ProgressBar, ProgressRing, Skeleton, Banner, EmptyState }",
        components: &[
            CompDef {
                name: "Spinner",
                desc_en: "Indeterminate circular loading indicator sized in pixels.",
                desc_vi: "Vòng xoay tải vô hạn tùy chỉnh kích thước theo pixel.",
                code: "<Spinner :size=\"24\" />",
            },
            CompDef {
                name: "ProgressBar",
                desc_en: "Horizontal progress indicator supporting 0..1 progress or indeterminate animation.",
                desc_vi: "Thanh tiến trình ngang hỗ trợ giá trị 0..1 hoặc chế độ chạy vô hạn.",
                code: "<ProgressBar :value=\"0.68\" />\n<ProgressBar :indeterminate=\"true\" />",
            },
            CompDef {
                name: "ProgressRing",
                desc_en: "Circular progress ring for quotas, storage, and metrics with customizable size, stroke thickness, tone, and center label/slot.",
                desc_vi: "Vòng tròn tiến trình hiển thị hạn mức, dung lượng hoặc chỉ số với kích thước, độ dày nét, màu tone và nhãn giữa.",
                code: "<ProgressRing :value=\"0.72\" :size=\"64\" :thickness=\"6\" tone=\"primary\" label=\"72%\" />",
            },
            CompDef {
                name: "Skeleton",
                desc_en: "Content placeholder shape while @await route data is loading.",
                desc_vi: "Khung giữ chỗ hiển thị trong lúc trang `@await` đang tải dữ liệu.",
                code: "<Row gap=\"sm\">\n    <Skeleton shape=\"circle\" />\n    <Stack fill=\"true\" gap=\"xs\">\n        <Skeleton shape=\"text\" />\n        <Skeleton shape=\"rect\" />\n    </Stack>\n</Row>",
            },
            CompDef {
                name: "Banner",
                desc_en: "Inline notice that stays on the page: info, success, warning or error, with an optional custom icon.",
                desc_vi: "Thông báo nằm trong trang: info, success, warning hoặc error, hỗ trợ chọn icon riêng.",
                code: "<Banner tone=\"warning\" icon=\"clock\" title=\"Signing\" message=\"Signing is not configured yet.\" />",
            },
            CompDef {
                name: "EmptyState",
                desc_en: "Placeholder for a list with nothing in it, with room for a call to action.",
                desc_vi: "Màn trống cho danh sách chưa có dữ liệu, có chỗ cho nút hành động.",
                code: "<EmptyState title=\"No builds yet\" message=\"Run your first build.\">\n    <Button variant=\"tonal\">Start a build</Button>\n</EmptyState>",
            },
        ],
    },
    GroupDef {
        slug: "overlays",
        title_en: "Overlays",
        title_vi: "Lớp phủ & Hộp thoại (Overlays)",
        summary_en: "Dropdown menus (with bottom/top placement), modal sheets/dialogs, confirmation alerts, toasts, and blocking loaders.",
        summary_vi: "Menu thả xuống (hỗ trợ mở trên/dưới), hộp thoại Modal/Sheet, xác nhận Alert, thông báo Toast và màn chắn Loading.",
        import_line: "@use saolaui::{ Menu, MenuItem, Modal, Alert, Toast, Loading }",
        components: &[
            CompDef {
                name: "Menu & MenuItem",
                desc_en: "Contextual dropdown or compact selection menu (such as language switchers or Apple Files-style sort menus) with item subtitles and section dividers.",
                desc_vi: "Menu thả xuống cho hành động, đổi ngôn ngữ hoặc lọc/sắp xếp (kiểu iOS Files), hỗ trợ phụ đề mục và vạch ngăn nhóm.",
                code: "<Menu label=\"Sort\" :caret=\"true\" placement=\"bottom\">\n    <MenuItem label=\"Date\" subtitle=\"Newest first\" :selected=\"true\" />\n    <MenuItem label=\"Name\" />\n    <MenuItem icon=\"trash\" label=\"Delete\" :divider=\"true\" :destructive=\"true\" />\n</Menu>",
            },
            CompDef {
                name: "Modal",
                desc_en: "Accessible dialog or mobile bottom sheet modal.",
                desc_vi: "Hộp thoại Modal dạng dialog trên desktop và bottom sheet trên di động.",
                code: "<Modal :open=\"modalOpen\" title=\"Compile Options\" variant=\"dialog\" @close(setModalOpen(false))>\n    <Text>Ready to export SwiftUI & Compose targets.</Text>\n</Modal>",
            },
            CompDef {
                name: "Alert",
                desc_en: "Native confirmation dialog with confirm/cancel handlers and destructive styling option.",
                desc_vi: "Hộp thoại xác nhận chuẩn hệ điều hành với hành động confirm/cancel và tùy chọn cảnh báo nguy hiểm.",
                code: "<Alert :open=\"alertOpen\" title=\"Delete build cache?\" message=\"Generated targets will be rebuilt.\" confirm=\"Delete\" cancel=\"Cancel\" :destructive=\"true\" @confirm(setAlertOpen(false)) @cancel(setAlertOpen(false)) />",
            },
            CompDef {
                name: "Toast",
                desc_en: "Transient notification banner with optional quick action and auto-dismiss duration.",
                desc_vi: "Thanh thông báo nổi ngắn hạn kèm nút hành động nhanh và tự ẩn sau thời gian cấu hình.",
                code: "<Toast :open=\"toastOpen\" message=\"Copied command to clipboard\" action=\"Dismiss\" @close(setToastOpen(false)) @action(setToastOpen(false)) />",
            },
            CompDef {
                name: "Loading",
                desc_en: "Fullscreen busy overlay during blocking asynchronous tasks.",
                desc_vi: "Lớp phủ chờ toàn màn hình cho tác vụ bất đồng bộ quan trọng.",
                code: "<Loading :open=\"submitting\" message=\"Packaging release...\" />",
            },
        ],
    },
    GroupDef {
        slug: "chat",
        title_en: "Chat",
        title_vi: "Hội thoại & AI (Chat)",
        summary_en: "Turn-based user/assistant chat bubbles and auto-expanding multi-row message composers.",
        summary_vi: "Bong bóng tin nhắn hai chiều (người dùng / trợ lý) và khung soạn tin tự co giãn.",
        import_line: "@use saolaui::{ Message, Composer, CodeBlock, TypingIndicator }",
        components: &[
            CompDef {
                name: "Message",
                desc_en: "Conversation message bubble aligned automatically by user or assistant role.",
                desc_vi: "Khối tin nhắn hội thoại tự căn lề và đổi màu sắc theo vai user hoặc assistant.",
                code: "<Message role=\"user\" name=\"Developer\">\n    <Text>Build todos/index.sao for iOS and Android.</Text>\n</Message>\n<Message role=\"assistant\" name=\"Saola CLI\">\n    <Text>Generated 6 SwiftUI views and 6 Compose screens.</Text>\n</Message>",
            },
            CompDef {
                name: "Composer",
                desc_en: "Auto-growing chat input box with attachment leading slot and send event.",
                desc_vi: "Khung nhập tin nhắn tự tăng số dòng kèm slot đính kèm đầu dòng và sự kiện send.",
                code: "<Composer placeholder=\"Ask Saola docs...\" :maxRows=\"4\" @send(sendPrompt($event))>\n    <IconButton #slot=\"leading\" icon=\"paperclip\" label=\"Attach\" />\n</Composer>",
            },
            CompDef {
                name: "CodeBlock",
                desc_en: "Monospace code with its language and a copy button.",
                desc_vi: "Khối mã đơn cách kèm tên ngôn ngữ và nút sao chép.",
                code: "<CodeBlock language=\"bash\" code=\"cargo add saola-ui\" />",
            },
            CompDef {
                name: "TypingIndicator",
                desc_en: "Three pulsing dots while a reply is on its way.",
                desc_vi: "Ba chấm nhấp nháy khi đang chờ trả lời.",
                code: "<TypingIndicator />",
            },
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn total() -> usize {
        GROUPS.iter().map(GroupDef::count).sum()
    }

    #[test]
    fn every_component_of_saola_ui_is_documented_in_its_group() {
        for (group, specs) in SPECS.as_object().unwrap() {
            let mut installed: Vec<&str> = specs.as_object().unwrap().keys().map(String::as_str).collect();
            let def = GROUPS
                .iter()
                .find(|g| g.slug == group)
                .unwrap_or_else(|| panic!("no group for {group}"));
            let mut listed: Vec<&str> = def.components.iter().flat_map(|c| parts(c.name)).collect();
            installed.sort_unstable();
            listed.sort_unstable();
            assert_eq!(listed, installed, "group {group}");
        }
    }

    #[test]
    fn rows_come_from_the_spec() {
        let (props, events, slots) = documented("overlays", "Menu & MenuItem");
        let row = |name: &str| {
            props
                .iter()
                .find(|p| p.name == name)
                .map(|p| (p.ty.as_str(), p.default.as_str()))
        };
        assert_eq!(row("placement"), Some(("bottom | top", "'bottom'")));
        assert_eq!(row("MenuItem.label"), Some(("string", "required")));
        assert_eq!(row("MenuItem.href"), Some(("url", "—")));
        assert!(events.contains("MenuItem.click"), "{events}");
        assert!(slots.contains("default"), "{slots}");
        assert_eq!(documented("chat", "Composer").1, "send (string)");
    }

    /// The numbers in the UI texts and the table of the docs page follow the installed library.
    #[test]
    fn texts_state_the_real_number_of_components() {
        for locale in ["en", "vi"] {
            let page = std::fs::read_to_string(format!("resources/docs/{locale}/ui-components.md")).unwrap();
            let texts = std::fs::read_to_string(format!("lang/{locale}/web.json")).unwrap();
            for (file, text) in [("ui-components.md", &page), ("web.json", &texts)] {
                let words: Vec<&str> = text.split_whitespace().collect();
                let stated: Vec<usize> = words
                    .windows(2)
                    .filter(|w| w[1].to_lowercase().starts_with("component"))
                    .filter_map(|w| w[0].trim_start_matches(|c: char| !c.is_ascii_digit()).parse().ok())
                    .collect();
                assert!(
                    !stated.is_empty() && stated.iter().all(|n| *n == total()),
                    "{locale}/{file} says {stated:?}, saola-ui has {}",
                    total()
                );
            }
            for def in GROUPS {
                let row = page.lines().find(|l| {
                    l.to_lowercase()
                        .starts_with(&format!("| {} | {} |", def.slug, def.count()))
                });
                let row = row
                    .unwrap_or_else(|| panic!("{locale}/ui-components.md: no row `{}` with {}", def.slug, def.count()));
                for name in def.components.iter().flat_map(|c| parts(c.name)) {
                    assert!(
                        row.contains(&format!("`{name}`")),
                        "{locale}/ui-components.md: {name} is missing"
                    );
                }
            }
        }
    }
}
