use serde::Serialize;
use serde_json::Value;

use crate::modules::docs::content::{fold_search, highlight_lines};

#[derive(Clone, Serialize)]
pub struct PropDoc {
    pub name: &'static str,
    pub ty: &'static str,
    pub default: &'static str,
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
    props: &'static [(&'static str, &'static str, &'static str)],
    slots: &'static str,
    code: &'static str,
}

fn pick(locale: &str, en: &str, vi: &str) -> String {
    if locale == "vi" { vi.to_owned() } else { en.to_owned() }
}

fn build_group(locale: &str, def: &GroupDef) -> UiGroup {
    let components = def
        .components
        .iter()
        .map(|c| ComponentDoc {
            id: slugify_id(c.name),
            name: c.name,
            import_path: format!("saolaui::{}::{}", def.slug, c.name),
            description: pick(locale, c.desc_en, c.desc_vi),
            props: c
                .props
                .iter()
                .map(|(name, ty, default)| PropDoc { name, ty, default })
                .collect(),
            slots: c.slots.to_owned(),
            code: c.code.to_owned(),
            code_lines: highlight_lines("sao", c.code),
        })
        .collect::<Vec<_>>();

    UiGroup {
        slug: def.slug,
        title: pick(locale, def.title_en, def.title_vi),
        summary: pick(locale, def.summary_en, def.summary_vi),
        import_line: def.import_line.to_owned(),
        import_lines: highlight_lines("sao", def.import_line),
        count: components.len(),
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
            count: g.components.len(),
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
            let prop_names: Vec<&str> = c.props.iter().map(|(n, _, _)| *n).collect();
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
        summary_en: "Theme tokens, surfaces, typography, vector icons, lazy images and user avatars.",
        summary_vi: "Hệ thống màu Theme, Surface, kiểu chữ, icon vector, ảnh tải lười và ảnh đại diện.",
        import_line: "@use saolaui::{ Theme, Surface, Text, Strong, Em, Icon, Image, Avatar }",
        components: &[
            CompDef {
                name: "Theme",
                desc_en: "Generates the full OKLCH color palette and typography tokens for light, dark, and contrast schemes.",
                desc_vi: "Sinh toàn bộ bảng màu OKLCH và token kiểu chữ cho chế độ sáng, tối và tương phản cao.",
                props: &[
                    ("seed", "string", "'#3569e6'"),
                    ("mode", "system | light | dark | contrast", "'system'"),
                    ("density", "comfortable | compact", "'comfortable'"),
                    ("style", "saola | glass | cupertino", "'saola'"),
                    ("surface", "tinted | neutral", "'tinted'"),
                    ("fontScale", "number", "1"),
                    ("press", "ripple | fade | none", "'ripple'"),
                ],
                slots: "default",
                code: "<Theme seed=\"#f04e00\" mode=\"system\" surface=\"neutral\">\n    @useBlock('content')\n</Theme>",
            },
            CompDef {
                name: "Surface",
                desc_en: "Themed container with material finish, elevation, border, corner shape, and token padding.",
                desc_vi: "Khung chứa chuẩn theo Theme hỗ trợ chất liệu nền, độ nổi, viền, bo góc và khoảng đệm.",
                props: &[
                    ("material", "solid | tonal | glass", "'solid'"),
                    ("elevation", "0 | 1 | 2 | 3 | 4 | 5", "0"),
                    ("shape", "none | xs | sm | md | lg | xl | full", "'md'"),
                    ("border", "boolean", "false"),
                    ("tone", "surface | surfaceContainer | …", "'surfaceContainerLow'"),
                    ("padding", "space (xs|sm|md|lg)", "'md'"),
                ],
                slots: "default, header, footer",
                code: "<Surface tone=\"surfaceContainerLow\" shape=\"lg\" :border=\"true\" padding=\"md\">\n    <Text variant=\"titleMedium\">System status: Operational</Text>\n</Surface>",
            },
            CompDef {
                name: "Text",
                desc_en: "Typography primitive mapped cleanly to Web CSS, SwiftUI Text, and Compose Text styles.",
                desc_vi: "Thành phần văn bản chuẩn ánh xạ đồng nhất sang CSS, SwiftUI Text và Compose Text.",
                props: &[
                    ("variant", "displayLarge..labelSmall", "'bodyMedium'"),
                    (
                        "color",
                        "onSurface | onSurfaceVariant | primary | error | …",
                        "'onSurface'",
                    ),
                    ("weight", "400 | 500 | 600 | 700 | bold…", "'regular'"),
                    ("align", "start | center | end | justify", "'start'"),
                    ("maxLines", "number", "0"),
                    ("ellipsis", "boolean", "false"),
                ],
                slots: "default",
                code: "<Text variant=\"titleMedium\" weight=\"bold\" color=\"primary\">\n    One view. Every screen.\n</Text>",
            },
            CompDef {
                name: "Strong",
                desc_en: "Inline emphasized bold text span compatible with rich text trees on Web and native.",
                desc_vi: "Đoạn nhấn mạnh chữ đậm nội tuyến hoạt động đồng nhất trên Web và cây rich-text native.",
                props: &[],
                slots: "default",
                code: "<Text>Compiled directly with <Strong>rust-saoc</Strong>.</Text>",
            },
            CompDef {
                name: "Em",
                desc_en: "Inline italic emphasis span inside Text blocks.",
                desc_vi: "Đoạn nhấn nghiêng nội tuyến bên trong khối Text.",
                props: &[],
                slots: "default",
                code: "<Text>No <Em>WebView</Em> required.</Text>",
            },
            CompDef {
                name: "Icon",
                desc_en: "Vector icon rendered from one 40+ SVG catalog into inline SVG, SwiftUI Path, Compose Vector, and Rust desktop nodes.",
                desc_vi: "Biểu tượng vector sinh từ một bộ SVG chung ra SVG web, SwiftUI Path, Compose Vector và Rust desktop.",
                props: &[
                    ("name", "icon", "required"),
                    ("size", "number", "20"),
                    ("color", "inherit | onSurface | primary | error | …", "'onSurface'"),
                    ("filled", "boolean", "false"),
                    ("weight", "number", "1.75"),
                    ("label", "string", "''"),
                ],
                slots: "",
                code: "<Icon name=\"saola-mark\" :size=\"24\" :filled=\"true\" :weight=\"0\" color=\"primary\" />",
            },
            CompDef {
                name: "Image",
                desc_en: "Cross-platform image with aspect ratio, object-fit, corner shape, placeholder, and lazy loading.",
                desc_vi: "Hiển thị hình ảnh đa nền tảng kèm tỷ lệ khung, chế độ fit, bo góc và tải lười.",
                props: &[
                    ("src", "string", "required"),
                    ("alt", "string", "''"),
                    ("fit", "cover | contain | fill | none", "'cover'"),
                    ("ratio", "number", "0"),
                    ("shape", "none | xs..full", "'none'"),
                    ("lazy", "boolean", "true"),
                ],
                slots: "",
                code: "<Image src=\"/images/preview.png\" alt=\"Preview\" :ratio=\"1.77\" shape=\"md\" fit=\"cover\" />",
            },
            CompDef {
                name: "Avatar",
                desc_en: "Circular user avatar showing an image URL with automatic initials fallback when empty.",
                desc_vi: "Ảnh đại diện hình tròn tự hiển thị chữ viết tắt từ tên khi chưa có URL ảnh.",
                props: &[("name", "string", "''"), ("src", "url", "''"), ("size", "number", "40")],
                slots: "",
                code: "<Avatar name=\"Saola Lab\" :size=\"40\" />",
            },
        ],
    },
    GroupDef {
        slug: "layout",
        title_en: "Layout",
        title_vi: "Bố cục (Layout)",
        summary_en: "Adaptive application shell (Scaffold), stacks, rows, responsive grids, cards, accordions, carousels, and scrolling.",
        summary_vi: "Khung ứng dụng thích ứng Scaffold, bố cục Row/Stack/Grid, thẻ Card, Accordion, Carousel và cuộn.",
        import_line: "@use saolaui::{ Scaffold, ScrollView, Box, Row, Stack, Grid, Card, Accordion, Carousel, Divider, Spacer, Hero, Footer }",
        components: &[
            CompDef {
                name: "Scaffold",
                desc_en: "Adaptive root shell switching cleanly between wide desktop header/rail (>=900px) and mobile topBar + bottomBar + drawer.",
                desc_vi: "Khung gốc tự chuyển đổi giữa header/rail desktop (>=900px) và topBar + bottomBar + drawer trên mobile.",
                props: &[
                    ("drawerOpen", "boolean", "false"),
                    ("sidebarWidth", "number", "260"),
                    ("skipLabel", "string", "'Skip to content'"),
                    ("drawerOnly", "boolean", "false"),
                ],
                slots: "rail, sidebar, header, topBar, bottomBar, default",
                code: "<Scaffold :drawerOpen=\"drawerOpen\" @drawerClose(setDrawerOpen(false))>\n    <header #slot=\"header\">...</header>\n    <TopAppBar #slot=\"topBar\" title=\"App\" />\n    <NavBar #slot=\"bottomBar\">...</NavBar>\n    <ScrollView fill=\"true\">@useBlock('content')</ScrollView>\n</Scaffold>",
            },
            CompDef {
                name: "ScrollView",
                desc_en: "Scroll container supporting fill expansion, spacing tokens, and pull-to-refresh.",
                desc_vi: "Vùng cuộn chuẩn hỗ trợ fill, khoảng cách token và sự kiện kéo làm mới.",
                props: &[
                    ("anchor", "top | bottom", "'top'"),
                    ("padding", "space", "'none'"),
                    ("gap", "space", "'none'"),
                    ("refreshing", "boolean", "false"),
                ],
                slots: "default",
                code: "<ScrollView fill=\"true\" padding=\"md\" gap=\"sm\">\n    @useBlock('content')\n</ScrollView>",
            },
            CompDef {
                name: "Box",
                desc_en: "Styled generic container supporting padding, border, elevation, and material background.",
                desc_vi: "Khối chứa đa năng hỗ trợ đệm, viền, độ nổi và nền theo chất liệu.",
                props: &[
                    ("padding", "space", "'none'"),
                    ("background", "string", "''"),
                    ("shape", "none..full", "'none'"),
                    ("border", "boolean", "false"),
                    ("elevation", "0..5", "0"),
                ],
                slots: "default",
                code: "<Box padding=\"md\" shape=\"md\" :border=\"true\">\n    <Text>Box content</Text>\n</Box>",
            },
            CompDef {
                name: "Row",
                desc_en: "Horizontal flex layout container with cross-platform gap, alignment, justification, and wrapping.",
                desc_vi: "Bố cục hàng ngang đồng bộ khoảng cách, căn lề và phân bố khoảng trống.",
                props: &[
                    ("gap", "space", "'sm'"),
                    ("align", "start | center | end | stretch", "'center'"),
                    ("justify", "start | center | end | between | around | evenly", "'start'"),
                    ("padding", "space", "'none'"),
                    ("wrap", "boolean", "false"),
                ],
                slots: "default",
                code: "<Row gap=\"sm\" align=\"center\" justify=\"between\">\n    <Text weight=\"semibold\">Build Status</Text>\n    <Badge label=\"Ready\" tone=\"primary\" />\n</Row>",
            },
            CompDef {
                name: "Stack",
                desc_en: "Vertical column layout container with spacing and alignment props.",
                desc_vi: "Bố cục cột dọc với thuộc tính căn lề và khoảng cách token.",
                props: &[
                    ("gap", "space", "'sm'"),
                    ("align", "start | center | end | stretch", "'stretch'"),
                    ("justify", "start..evenly", "'start'"),
                    ("padding", "space", "'none'"),
                ],
                slots: "default",
                code: "<Stack gap=\"md\" padding=\"md\">\n    <Text variant=\"titleMedium\">Line one</Text>\n    <Text color=\"onSurfaceVariant\">Line two</Text>\n</Stack>",
            },
            CompDef {
                name: "Grid",
                desc_en: "Responsive multi-column grid adapting automatically from a minimum item width.",
                desc_vi: "Lưới tự chia số cột dựa theo bề rộng tối thiểu của mỗi mục.",
                props: &[("minItemWidth", "number", "240"), ("gap", "space", "'md'")],
                slots: "default",
                code: "<Grid :minItemWidth=\"220\" gap=\"md\">\n    <Card title=\"Web\" variant=\"outlined\" />\n    <Card title=\"iOS & Android\" variant=\"outlined\" />\n</Grid>",
            },
            CompDef {
                name: "Card",
                desc_en: "Structured card surface with built-in title, subtitle, and three material variants.",
                desc_vi: "Thẻ nội dung có sẵn tiêu đề, phụ đề và ba kiểu hiển thị elevated/filled/outlined.",
                props: &[
                    ("title", "string", "''"),
                    ("subtitle", "string", "''"),
                    ("variant", "elevated | filled | outlined", "'elevated'"),
                ],
                slots: "default",
                code: "<Card title=\"Native Target\" subtitle=\"Zero WebView overhead\" variant=\"outlined\">\n    <Text variant=\"bodySmall\">Compiled to SwiftUI & Jetpack Compose.</Text>\n</Card>",
            },
            CompDef {
                name: "Accordion",
                desc_en: "Collapsible section header and body with interactive toggle event.",
                desc_vi: "Khối thu gọn/mở rộng nội dung kèm sự kiện toggle.",
                props: &[("title", "string", "required"), ("open", "boolean", "false")],
                slots: "default",
                code: "<Accordion title=\"Compiler output targets\" :open=\"accOpen\" @toggle(setAccOpen(!accOpen))>\n    <Text>MiniJinja SSR, Vite JS, SwiftUI, Jetpack Compose, and Desktop Rust.</Text>\n</Accordion>",
            },
            CompDef {
                name: "Carousel",
                desc_en: "Horizontal snap-scrolling gallery strip for cards and media items.",
                desc_vi: "Băng cuộn ngang hỗ trợ snap cho bộ sưu tập thẻ và ảnh.",
                props: &[
                    ("gap", "space", "'md'"),
                    ("padding", "space", "'none'"),
                    ("snap", "boolean", "true"),
                ],
                slots: "default",
                code: "<Carousel gap=\"md\" :snap=\"true\">\n    <Card title=\"Step 1\" variant=\"filled\" />\n    <Card title=\"Step 2\" variant=\"filled\" />\n</Carousel>",
            },
            CompDef {
                name: "Divider",
                desc_en: "Horizontal or vertical hairline separator supporting insets and custom thickness.",
                desc_vi: "Đường kẻ phân cách ngang hoặc dọc với tùy chọn thụt lề và độ dày.",
                props: &[
                    ("inset", "space", "'none'"),
                    ("vertical", "boolean", "false"),
                    ("thickness", "number", "1"),
                ],
                slots: "",
                code: "<Divider inset=\"none\" :thickness=\"1\" />",
            },
            CompDef {
                name: "Spacer",
                desc_en: "Fixed-size token gap spacer for fine alignment inside rows or stacks.",
                desc_vi: "Khoảng trống theo kích thước token dùng để giãn cách trong Row hoặc Stack.",
                props: &[("size", "space", "'md'")],
                slots: "",
                code: "<Spacer size=\"lg\" />",
            },
            CompDef {
                name: "Hero",
                desc_en: "Page opening block: eyebrow, large title, subtitle and actions.",
                desc_vi: "Khối mở đầu trang: dòng dẫn, tiêu đề lớn, mô tả và nút hành động.",
                props: &[
                    ("title", "string", "required"),
                    ("subtitle", "string", "''"),
                    ("eyebrow", "string", "''"),
                    ("align", "center | start", "'center'"),
                ],
                slots: "default",
                code: "<Hero title=\"Write once\" subtitle=\"Web and native from one source\">\n    <Button>Get started</Button>\n</Hero>",
            },
            CompDef {
                name: "Footer",
                desc_en: "Site footer with free content and a closing note.",
                desc_vi: "Chân trang với nội dung tự do và dòng ghi chú cuối.",
                props: &[("note", "string", "''")],
                slots: "default",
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
                props: &[
                    (
                        "variant",
                        "filled | tonal | outlined | text | elevated | glass",
                        "'filled'",
                    ),
                    ("size", "sm | md | lg", "'md'"),
                    ("disabled", "boolean", "false"),
                    ("loading", "boolean", "false"),
                    ("icon", "icon", "''"),
                    ("trailingIcon", "icon", "''"),
                    ("fullWidth", "boolean", "false"),
                ],
                slots: "default",
                code: "<Button variant=\"filled\" icon=\"plus\" @click(submit())>Create Project</Button>\n<Button variant=\"outlined\" size=\"sm\">Cancel</Button>",
            },
            CompDef {
                name: "IconButton",
                desc_en: "Compact accessible icon trigger with standard, filled, tonal, and outlined variants.",
                desc_vi: "Nút icon nhỏ gọn đạt chuẩn truy cập với 4 biến thể standard, filled, tonal, outlined.",
                props: &[
                    ("icon", "icon", "required"),
                    ("label", "string", "required"),
                    ("variant", "standard | filled | tonal | outlined", "'standard'"),
                    ("size", "sm | md | lg", "'md'"),
                    ("selected", "boolean", "false"),
                    ("disabled", "boolean", "false"),
                ],
                slots: "",
                code: "<IconButton icon=\"settings\" label=\"Settings\" variant=\"tonal\" @click(openSettings()) />",
            },
            CompDef {
                name: "Fab",
                desc_en: "Floating Action Button for primary screen creation flows.",
                desc_vi: "Nút hành động nổi (Floating Action Button) cho thao tác tạo mới chính.",
                props: &[
                    ("icon", "icon", "required"),
                    ("label", "string", "''"),
                    ("size", "sm | md | lg", "'md'"),
                ],
                slots: "",
                code: "<Fab icon=\"plus\" label=\"New task\" size=\"md\" @click(createTask()) />",
            },
            CompDef {
                name: "Chip",
                desc_en: "Selectable filter or tag pill with optional icon and disabled state.",
                desc_vi: "Thẻ chọn lọc hoặc gắn nhãn trạng thái có thể bật/tắt kèm icon.",
                props: &[
                    ("label", "string", "required"),
                    ("icon", "icon", "''"),
                    ("selected", "boolean", "false"),
                    ("disabled", "boolean", "false"),
                ],
                slots: "",
                code: "<Chip label=\"SwiftUI\" icon=\"sparkles\" :selected=\"chipA\" @click(setChipA(!chipA)) />",
            },
            CompDef {
                name: "Link",
                desc_en: "Named-route link adhering to Saola URL rules without hardcoding internal paths.",
                desc_vi: "Liên kết theo tên route tuân thủ luật URL của Saola, không viết cứng đường dẫn.",
                props: &[
                    ("to", "route", "required"),
                    ("params", "object", "{}"),
                    ("external", "boolean", "false"),
                    ("underline", "hover | always | none", "'hover'"),
                    ("disabled", "boolean", "false"),
                ],
                slots: "default",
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
                props: &[
                    ("value", "string", "''"),
                    ("label", "string", "''"),
                    ("placeholder", "string", "''"),
                    ("type", "text | password | email | number | tel | url", "'text'"),
                    ("multiline", "boolean", "false"),
                    ("rows", "number", "3"),
                    ("error", "string", "''"),
                ],
                slots: "",
                code: "<TextField label=\"Project Name\" placeholder=\"Enter name\" :value=\"name\" @input(setName($event)) />",
            },
            CompDef {
                name: "SearchField",
                desc_en: "Search bar with clear action and live input/submit events.",
                desc_vi: "Ô tìm kiếm tích hợp sẵn biểu tượng kính lúp và sự kiện input/submit.",
                props: &[("placeholder", "string", "'Search'"), ("disabled", "boolean", "false")],
                slots: "",
                code: "<SearchField placeholder=\"Search components...\" @input(setQuery($event)) />",
            },
            CompDef {
                name: "Checkbox",
                desc_en: "Accessible checkbox mapped cleanly to native OS controls.",
                desc_vi: "Ô đánh dấu lựa chọn đồng bộ giao diện bản địa trên từng hệ điều hành.",
                props: &[
                    ("checked", "boolean", "false"),
                    ("label", "string", "required"),
                    ("disabled", "boolean", "false"),
                ],
                slots: "",
                code: "<Checkbox :checked=\"agreed\" label=\"Accept MIT license\" @change(setAgreed(!agreed)) />",
            },
            CompDef {
                name: "Radio",
                desc_en: "Mutually exclusive option radio button.",
                desc_vi: "Nút chọn đơn (Radio button) cho các tùy chọn loại trừ lẫn nhau.",
                props: &[
                    ("checked", "boolean", "false"),
                    ("label", "string", "required"),
                    ("disabled", "boolean", "false"),
                ],
                slots: "",
                code: "<Radio :checked=\"tier === 0\" label=\"SSR + Hydration\" @select(setTier(0)) />",
            },
            CompDef {
                name: "Switch",
                desc_en: "On/off toggle switch rendered with native Switch/Toggle semantics.",
                desc_vi: "Công tắc bật/tắt sử dụng thành phần Switch/Toggle chuẩn OS.",
                props: &[
                    ("checked", "boolean", "false"),
                    ("label", "string", "required"),
                    ("disabled", "boolean", "false"),
                ],
                slots: "",
                code: "<Switch :checked=\"autoSync\" label=\"Auto-sync language\" @change(setAutoSync(!autoSync)) />",
            },
            CompDef {
                name: "Slider",
                desc_en: "Continuous or stepped range slider.",
                desc_vi: "Thanh kéo giá trị theo bước min/max/step.",
                props: &[
                    ("value", "number", "0"),
                    ("min", "number", "0"),
                    ("max", "number", "100"),
                    ("step", "number", "1"),
                ],
                slots: "",
                code: "<Slider :value=\"volume\" :min=\"0\" :max=\"100\" :step=\"4\" @change(setVolume($event)) />",
            },
            CompDef {
                name: "Select & SelectOption",
                desc_en: "Platform-adaptive select picker populated by SelectOption items.",
                desc_vi: "Menu chọn danh sách với các mục SelectOption bên trong.",
                props: &[
                    ("label", "string", "''"),
                    ("placeholder", "string", "''"),
                    ("disabled", "boolean", "false"),
                ],
                slots: "default (SelectOption)",
                code: "<Select label=\"Target Engine\">\n    <SelectOption value=\"swiftui\" label=\"SwiftUI (iOS & macOS)\" :selected=\"true\" />\n    <SelectOption value=\"compose\" label=\"Jetpack Compose (Android)\" />\n</Select>",
            },
            CompDef {
                name: "Segment & SegmentItem",
                desc_en: "Segmented tab bar control pairing SegmentItem triggers.",
                desc_vi: "Thanh chọn phân đoạn nhiều lựa chọn ngang hàng qua các SegmentItem.",
                props: &[],
                slots: "default (SegmentItem)",
                code: "<Segment>\n    <SegmentItem label=\"Web\" :selected=\"seg === 0\" @click(setSeg(0)) />\n    <SegmentItem label=\"Native\" :selected=\"seg === 1\" @click(setSeg(1)) />\n</Segment>",
            },
            CompDef {
                name: "DatePicker",
                desc_en: "Date or time input mapped to OS pickers on iOS, Android, and Web.",
                desc_vi: "Bộ chọn ngày hoặc giờ dùng trình chọn chuẩn của hệ điều hành.",
                props: &[
                    ("value", "string", "''"),
                    ("mode", "date | time", "'date'"),
                    ("label", "string", "''"),
                    ("disabled", "boolean", "false"),
                ],
                slots: "",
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
                desc_en: "Mobile/compact top header with leading menu/back button, title, and trailing actions.",
                desc_vi: "Thanh tiêu đề phía trên cho mobile/compact hỗ trợ nút dẫn đầu, tiêu đề và hành động cuối.",
                props: &[
                    ("title", "string", "required"),
                    ("size", "small | large", "'small'"),
                    ("backButton", "boolean", "false"),
                ],
                slots: "leading, trailing, default",
                code: "<TopAppBar title=\"Workspace\" size=\"small\">\n    <IconButton #slot=\"leading\" icon=\"menu\" label=\"Menu\" />\n    <IconButton #slot=\"trailing\" icon=\"search\" label=\"Search\" />\n</TopAppBar>",
            },
            CompDef {
                name: "NavBar",
                desc_en: "Bottom navigation bar housing primary top-level NavItem destinations on narrow viewports.",
                desc_vi: "Thanh tab điều hướng phía dưới chứa các NavItem chính trên màn hình hẹp.",
                props: &[("variant", "standard | floating", "'standard'")],
                slots: "default (NavItem)",
                code: "<NavBar variant=\"standard\">\n    <NavItem icon=\"home\" label=\"Home\" :active=\"true\" to=\"web.home\" />\n    <NavItem icon=\"book\" label=\"Docs\" to=\"web.docs.show\" :params=\"{ slug: 'introduction' }\" />\n</NavBar>",
            },
            CompDef {
                name: "NavRail",
                desc_en: "Vertical desktop/tablet navigation rail with header, item stack, and footer slots.",
                desc_vi: "Thanh điều hướng dọc bên trái cho desktop/tablet gồm slot header, giữa và footer.",
                props: &[],
                slots: "header, default, footer",
                code: "<NavRail>\n    <Icon #slot=\"header\" name=\"saola-mark\" :size=\"22\" />\n    <NavItem icon=\"home\" label=\"Home\" :active=\"true\" to=\"web.home\" />\n</NavRail>",
            },
            CompDef {
                name: "NavItem",
                desc_en: "Unified destination item compatible with both NavBar and NavRail, supporting badges and route params.",
                desc_vi: "Mục đích điều hướng dùng chung cho cả NavBar và NavRail, hỗ trợ badge thông báo và route params.",
                props: &[
                    ("icon", "icon", "required"),
                    ("label", "string", "required"),
                    ("active", "boolean", "false"),
                    ("badge", "string", "''"),
                    ("to", "route", "''"),
                ],
                slots: "",
                code: "<NavItem icon=\"sparkles\" label=\"Saola UI\" :active=\"true\" badge=\"61\" to=\"web.ui.show\" :params=\"{ group: 'foundation' }\" />",
            },
            CompDef {
                name: "Shortcut",
                desc_en: "Round icon tile with a label underneath, for the shortcuts on a home screen.",
                desc_vi: "Ô tròn chứa icon, nhãn bên dưới: lối tắt trên trang chủ.",
                props: &[
                    ("icon", "icon", "required"),
                    ("label", "string", "required"),
                    ("tone", "string", "'default'"),
                ],
                slots: "",
                code: "<Shortcut icon=\"palette\" label=\"Design\" tone=\"accent\" />",
            },
            CompDef {
                name: "Breadcrumbs & Breadcrumb",
                desc_en: "Hierarchical location trail with clickable parent nodes and current indicator.",
                desc_vi: "Chuỗi đường dẫn phân cấp giúp người dùng quay lại cấp cha dễ dàng.",
                props: &[("label", "string", "required"), ("current", "boolean", "false")],
                slots: "default (Breadcrumb)",
                code: "<Breadcrumbs>\n    <Breadcrumb label=\"Saola UI\" />\n    <Breadcrumb label=\"Navigation\" :current=\"true\" />\n</Breadcrumbs>",
            },
            CompDef {
                name: "Tabs & TabItem",
                desc_en: "Underlined tab strip that switches between views on the same page; scrolls horizontally when narrow.",
                desc_vi: "Dải tab gạch chân để đổi nội dung trên cùng một trang; cuộn ngang khi hẹp.",
                props: &[
                    ("label", "string", "required"),
                    ("selected", "boolean", "false"),
                    ("icon", "string", "''"),
                    ("count", "string", "''"),
                ],
                slots: "default",
                code: "<Tabs>\n    <TabItem label=\"Overview\" :selected=\"tab === 0\" @click(setTab(0)) />\n    <TabItem label=\"Builds\" count=\"12\" :selected=\"tab === 1\" @click(setTab(1)) />\n</Tabs>",
            },
            CompDef {
                name: "Pagination",
                desc_en: "Previous / next pager with the current page out of the total.",
                desc_vi: "Phân trang trước/sau kèm trang hiện tại trên tổng số.",
                props: &[
                    ("page", "number", "1"),
                    ("pages", "number", "1"),
                    ("previousLabel", "string", "'Trang trước'"),
                    ("nextLabel", "string", "'Trang sau'"),
                ],
                slots: "",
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
                props: &[
                    ("headline", "string", "required"),
                    ("supporting", "string", "''"),
                    ("icon", "icon", "''"),
                    ("selected", "boolean", "false"),
                    ("disabled", "boolean", "false"),
                ],
                slots: "leading, trailing",
                code: "<ListItem headline=\"iOS & macOS Build\" supporting=\"Compiled cleanly with SwiftUI\" icon=\"check-circle\">\n    <Badge #slot=\"trailing\" label=\"Ready\" tone=\"primary\" />\n</ListItem>",
            },
            CompDef {
                name: "SectionHeader",
                desc_en: "Section title header with optional subtitle and drill-down chevron.",
                desc_vi: "Tiêu đề phân nhóm danh sách kèm phụ đề và mũi tên điều hướng tùy chọn.",
                props: &[
                    ("title", "string", "required"),
                    ("subtitle", "string", "''"),
                    ("chevron", "boolean", "false"),
                ],
                slots: "",
                code: "<SectionHeader title=\"Recent Builds\" subtitle=\"Last 24 hours\" :chevron=\"true\" />",
            },
            CompDef {
                name: "Badge",
                desc_en: "Compact status indicator badge in primary, neutral, or error tone.",
                desc_vi: "Nhãn trạng thái nhỏ gọn với ba sắc thái primary, neutral và error.",
                props: &[
                    ("label", "string", "required"),
                    ("tone", "primary | neutral | error", "'primary'"),
                ],
                slots: "",
                code: "<Badge label=\"v0.6\" tone=\"primary\" />\n<Badge label=\"Beta\" tone=\"neutral\" />",
            },
            CompDef {
                name: "Cover",
                desc_en: "Rich media/banner card combining backdrop color or image with title and subtitle.",
                desc_vi: "Thẻ bìa nổi bật kết hợp ảnh/màu nền cùng tiêu đề và phụ đề.",
                props: &[
                    ("title", "string", "required"),
                    ("subtitle", "string", "''"),
                    ("color", "string", "''"),
                    ("src", "string", "''"),
                    ("ratio", "number", "1.77"),
                ],
                slots: "",
                code: "<Cover title=\"Saola Ecosystem\" subtitle=\"Write once, ship native\" color=\"#f04e00\" />",
            },
            CompDef {
                name: "Rating",
                desc_en: "Star rating summary with score and optional review count.",
                desc_vi: "Hiển thị điểm đánh giá sao kèm tổng số lượt bình chọn.",
                props: &[("value", "string", "required"), ("count", "string", "''")],
                slots: "",
                code: "<Rating value=\"4.9\" count=\"128\" />",
            },
            CompDef {
                name: "ReorderList & ReorderItem",
                desc_en: "Drag-and-drop reorderable list emitting unified reorder indices on Web and native.",
                desc_vi: "Danh sách hỗ trợ kéo thả thay đổi thứ tự đồng bộ giữa Web và native.",
                props: &[],
                slots: "default (ReorderItem)",
                code: "<ReorderList @reorder(moveItem($event))>\n    <ReorderItem><ListItem headline=\"First item\" icon=\"grip\" /></ReorderItem>\n    <ReorderItem><ListItem headline=\"Second item\" icon=\"grip\" /></ReorderItem>\n</ReorderList>",
            },
            CompDef {
                name: "SwipeItem & SwipeAction",
                desc_en: "Swipe-to-reveal row exposing primary, danger, or neutral contextual actions.",
                desc_vi: "Dòng dữ liệu hỗ trợ vuốt ngang để mở các nút thao tác ngữ cảnh.",
                props: &[
                    ("label", "string", "required"),
                    ("icon", "icon", "''"),
                    ("tone", "primary | danger | neutral", "'neutral'"),
                ],
                slots: "default, actions (SwipeAction)",
                code: "<SwipeItem>\n    <ListItem headline=\"Draft release notes\" />\n    <SwipeAction #slot=\"actions\" label=\"Archive\" icon=\"archive\" tone=\"neutral\" />\n    <SwipeAction #slot=\"actions\" label=\"Delete\" icon=\"trash\" tone=\"danger\" />\n</SwipeItem>",
            },
            CompDef {
                name: "Stat",
                desc_en: "One key figure with its label and an optional hint.",
                desc_vi: "Một con số chính kèm nhãn và dòng ghi chú tùy chọn.",
                props: &[
                    ("label", "string", "required"),
                    ("value", "string", "required"),
                    ("hint", "string", "''"),
                    ("icon", "string", "''"),
                    ("tone", "neutral | success | error", "'neutral'"),
                ],
                slots: "",
                code: "<Stat label=\"Builds\" value=\"128\" hint=\"+12 this week\" tone=\"success\" />",
            },
            CompDef {
                name: "MediaCard",
                desc_en: "Square artwork tile with a title and subtitle, for albums, artists or products.",
                desc_vi: "Thẻ ảnh vuông kèm tên và phụ đề, dùng cho album, nghệ sĩ, sản phẩm.",
                props: &[
                    ("title", "string", "required"),
                    ("subtitle", "string", "''"),
                    ("src", "string", "''"),
                    ("shape", "rounded | circle", "'rounded'"),
                    ("icon", "icon", "'image'"),
                ],
                slots: "",
                code: "<MediaCard title=\"Night Drive\" subtitle=\"Saola Band\" @click(open()) />",
            },
            CompDef {
                name: "MiniPlayer",
                desc_en: "Now-playing bar with artwork, play or pause, next and a progress line.",
                desc_vi: "Thanh đang phát: bìa, phát hoặc dừng, bài kế và vạch tiến độ.",
                props: &[
                    ("title", "string", "required"),
                    ("subtitle", "string", "''"),
                    ("src", "string", "''"),
                    ("playing", "boolean", "false"),
                    ("progress", "number (0–100)", "0"),
                ],
                slots: "",
                code: "<MiniPlayer title=\"Night Drive\" subtitle=\"Saola Band\" :progress=\"40\" @toggle(toggle()) />",
            },
            CompDef {
                name: "Table",
                desc_en: "Data table built from TableRow and TableCell; columns share the width equally.",
                desc_vi: "Bảng dữ liệu ghép từ TableRow và TableCell; các cột chia đều bề ngang.",
                props: &[("label", "string", "''")],
                slots: "default",
                code: "<Table label=\"Invoices\">\n    <TableRow :header=\"true\"><TableCell text=\"Plan\" /><TableCell text=\"Price\" align=\"end\" /></TableRow>\n    <TableRow><TableCell text=\"Pro\" /><TableCell text=\"299.000 đ\" align=\"end\" /></TableRow>\n</Table>",
            },
            CompDef {
                name: "TableRow",
                desc_en: "One row of a Table.",
                desc_vi: "Một hàng của Table.",
                props: &[("header", "boolean", "false"), ("selected", "boolean", "false")],
                slots: "default",
                code: "<TableRow :selected=\"true\" @click(pick())><TableCell text=\"Pro\" /></TableRow>",
            },
            CompDef {
                name: "TableCell",
                desc_en: "One cell, with plain text or any content.",
                desc_vi: "Một ô, chứa chữ hoặc nội dung bất kỳ.",
                props: &[("text", "string", "''"), ("align", "start | end", "'start'")],
                slots: "default",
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
        import_line: "@use saolaui::{ Spinner, ProgressBar, Skeleton, Banner, EmptyState }",
        components: &[
            CompDef {
                name: "Spinner",
                desc_en: "Indeterminate circular loading indicator sized in pixels.",
                desc_vi: "Vòng xoay tải vô hạn tùy chỉnh kích thước theo pixel.",
                props: &[("size", "number", "24")],
                slots: "",
                code: "<Spinner :size=\"24\" />",
            },
            CompDef {
                name: "ProgressBar",
                desc_en: "Horizontal progress indicator supporting 0..1 progress or indeterminate animation.",
                desc_vi: "Thanh tiến trình ngang hỗ trợ giá trị 0..1 hoặc chế độ chạy vô hạn.",
                props: &[("value", "number", "0"), ("indeterminate", "boolean", "false")],
                slots: "",
                code: "<ProgressBar :value=\"0.68\" />\n<ProgressBar :indeterminate=\"true\" />",
            },
            CompDef {
                name: "Skeleton",
                desc_en: "Content placeholder shape while @await route data is loading.",
                desc_vi: "Khung giữ chỗ hiển thị trong lúc trang `@await` đang tải dữ liệu.",
                props: &[("shape", "text | rect | circle", "'text'")],
                slots: "",
                code: "<Row gap=\"sm\">\n    <Skeleton shape=\"circle\" />\n    <Stack fill=\"true\" gap=\"xs\">\n        <Skeleton shape=\"text\" />\n        <Skeleton shape=\"rect\" />\n    </Stack>\n</Row>",
            },
            CompDef {
                name: "Banner",
                desc_en: "Inline notice that stays on the page: info, success, warning or error.",
                desc_vi: "Thông báo nằm trong trang: info, success, warning hoặc error.",
                props: &[
                    ("tone", "info | success | warning | error", "'info'"),
                    ("title", "string", "''"),
                    ("message", "string", "''"),
                ],
                slots: "default",
                code: "<Banner tone=\"warning\" title=\"Signing\" message=\"Signing is not configured yet.\" />",
            },
            CompDef {
                name: "EmptyState",
                desc_en: "Placeholder for a list with nothing in it, with room for a call to action.",
                desc_vi: "Màn trống cho danh sách chưa có dữ liệu, có chỗ cho nút hành động.",
                props: &[
                    ("title", "string", "required"),
                    ("message", "string", "''"),
                    ("icon", "string", "'archive'"),
                ],
                slots: "default",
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
                desc_en: "Contextual dropdown or compact selection menu (such as language switchers) supporting bottom or top placement.",
                desc_vi: "Menu thả xuống cho hành động hoặc chọn giá trị (như đổi ngôn ngữ), hỗ trợ mở lên trên với placement=\"top\".",
                props: &[
                    ("icon", "icon", "'more-vertical'"),
                    ("label", "string", "''"),
                    ("caret", "boolean", "false"),
                    ("placement", "bottom | top", "'bottom'"),
                ],
                slots: "default (MenuItem)",
                code: "<Menu label=\"English\" :caret=\"true\" placement=\"bottom\">\n    <MenuItem label=\"English\" :selected=\"true\" href=\"/ui/overlays\" />\n    <MenuItem label=\"Tiếng Việt\" href=\"/vi/ui/overlays\" />\n</Menu>",
            },
            CompDef {
                name: "Modal",
                desc_en: "Accessible dialog or mobile bottom sheet modal.",
                desc_vi: "Hộp thoại Modal dạng dialog trên desktop và bottom sheet trên di động.",
                props: &[
                    ("open", "boolean", "false"),
                    ("title", "string", "required"),
                    ("variant", "sheet | dialog", "'dialog'"),
                ],
                slots: "default",
                code: "<Modal :open=\"modalOpen\" title=\"Compile Options\" variant=\"dialog\" @close(setModalOpen(false))>\n    <Text>Ready to export SwiftUI & Compose targets.</Text>\n</Modal>",
            },
            CompDef {
                name: "Alert",
                desc_en: "Native confirmation dialog with confirm/cancel handlers and destructive styling option.",
                desc_vi: "Hộp thoại xác nhận chuẩn hệ điều hành với hành động confirm/cancel và tùy chọn cảnh báo nguy hiểm.",
                props: &[
                    ("open", "boolean", "false"),
                    ("title", "string", "required"),
                    ("message", "string", "required"),
                    ("confirm", "string", "'OK'"),
                    ("cancel", "string", "''"),
                    ("destructive", "boolean", "false"),
                ],
                slots: "",
                code: "<Alert :open=\"alertOpen\" title=\"Delete build cache?\" message=\"Generated targets will be rebuilt.\" confirm=\"Delete\" cancel=\"Cancel\" :destructive=\"true\" @confirm(setAlertOpen(false)) @cancel(setAlertOpen(false)) />",
            },
            CompDef {
                name: "Toast",
                desc_en: "Transient notification banner with optional quick action and auto-dismiss duration.",
                desc_vi: "Thanh thông báo nổi ngắn hạn kèm nút hành động nhanh và tự ẩn sau thời gian cấu hình.",
                props: &[
                    ("open", "boolean", "false"),
                    ("message", "string", "required"),
                    ("action", "string", "''"),
                    ("duration", "number", "3000"),
                ],
                slots: "",
                code: "<Toast :open=\"toastOpen\" message=\"Copied command to clipboard\" action=\"Dismiss\" @close(setToastOpen(false)) @action(setToastOpen(false)) />",
            },
            CompDef {
                name: "Loading",
                desc_en: "Fullscreen busy overlay during blocking asynchronous tasks.",
                desc_vi: "Lớp phủ chờ toàn màn hình cho tác vụ bất đồng bộ quan trọng.",
                props: &[
                    ("open", "boolean", "false"),
                    ("message", "string", "''"),
                    ("duration", "number", "0"),
                ],
                slots: "",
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
                props: &[("role", "user | assistant", "required"), ("name", "string", "''")],
                slots: "default",
                code: "<Message role=\"user\" name=\"Developer\">\n    <Text>Build todos/index.sao for iOS and Android.</Text>\n</Message>\n<Message role=\"assistant\" name=\"Saola CLI\">\n    <Text>Generated 6 SwiftUI views and 6 Compose screens.</Text>\n</Message>",
            },
            CompDef {
                name: "Composer",
                desc_en: "Auto-growing chat input box with attachment leading slot and send event.",
                desc_vi: "Khung nhập tin nhắn tự tăng số dòng kèm slot đính kèm đầu dòng và sự kiện send.",
                props: &[
                    ("placeholder", "string", "'Write a message...'"),
                    ("disabled", "boolean", "false"),
                    ("maxRows", "number", "5"),
                ],
                slots: "leading",
                code: "<Composer placeholder=\"Ask Saola docs...\" :maxRows=\"4\" @send(sendPrompt($event))>\n    <IconButton #slot=\"leading\" icon=\"paperclip\" label=\"Attach\" />\n</Composer>",
            },
            CompDef {
                name: "CodeBlock",
                desc_en: "Monospace code with its language and a copy button.",
                desc_vi: "Khối mã đơn cách kèm tên ngôn ngữ và nút sao chép.",
                props: &[("code", "string", "required"), ("language", "string", "''")],
                slots: "",
                code: "<CodeBlock language=\"bash\" code=\"cargo add saola-ui\" />",
            },
            CompDef {
                name: "TypingIndicator",
                desc_en: "Three pulsing dots while a reply is on its way.",
                desc_vi: "Ba chấm nhấp nháy khi đang chờ trả lời.",
                props: &[("label", "string", "'Đang trả lời'")],
                slots: "",
                code: "<TypingIndicator />",
            },
        ],
    },
];
