//! The "Navigation" category sections.

use super::super::*;
use dodai_gpui::TabItem;

impl Showcase {
    /// The builders of this category, one per group of sections (built lazily).
    pub(crate) fn groups_navigation() -> Vec<Group> {
        vec![
            Self::popovers_section,
            Self::menu_section,
            Self::chrome_section,
            Self::tabs_section,
            Self::tree_section,
            Self::gizmo_section,
            Self::sidebar_section,
            Self::strips_section,
            Self::carousel_section,
            Self::overlay_section,
            Self::app_bar_section,
            Self::structure_section,
        ]
    }

    /// Destinations of the bar, rail and drawer demos; `tag` keeps the element ids apart.
    fn nav_items(
        &self,
        me: &gpui::Entity<Self>,
        tag: &'static str,
    ) -> Vec<dodai_gpui::NavigationItem> {
        let sel = self.nav;
        [
            (IconName::Home, "Home", None),
            (IconName::Mail, "Mail", Some("3")),
            (IconName::Star, "Saved", None),
            (IconName::Settings, "Settings", None),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (icon, label, badge))| {
            let m = me.clone();
            let mut it = dodai_gpui::NavigationItem::new((tag, i), label)
                .icon(icon)
                .selected(i == sel)
                .on_click(move |_, _, cx| {
                    m.update(cx, |s, cx| {
                        s.nav = i;
                        cx.notify();
                    })
                });
            if let Some(b) = badge {
                it = it.badge(b);
            }
            it
        })
        .collect()
    }

    fn popovers_section(&mut self, cx: &mut Context<Self>) -> Vec<Section> {
        let t = theme_of(cx);
        let gap = px(t.spacing.md);
        let row = || div().flex().flex_wrap().items_center().gap(gap);
        let col = || div().flex().flex_col().gap(gap);
        let mut out: Vec<Section> = Vec::new();
        let popovers = row()
            .child(
                dodai_gpui::Popover::new("pop")
                    .trigger(Button::new("pop-btn", "Popover").variant(ButtonVariant::Outline))
                    .content(
                        col()
                            .child(Label::new("Popover"))
                            .child(Muted::new("Click outside or press Esc to close."))
                            .child(Button::new("pop-in", "Action")),
                    )
                    .width(240.0),
            )
            .child(
                dodai_gpui::HoverCard::new("hc")
                    .trigger(
                        div()
                            .px(px(8.0))
                            .text_color(hsla(t.palette.link))
                            .child("@hover-me"),
                    )
                    .content(
                        row().child(dodai_gpui::Avatar::new("DD").size(40.0)).child(
                            col()
                                .child(Label::new("Dodai UI"))
                                .child(Muted::new("Design system for Rust UIs")),
                        ),
                    ),
            )
            .child(
                dodai_gpui::ContextMenu::new("ctx")
                    .child(
                        div()
                            .px(px(24.0))
                            .py(px(14.0))
                            .rounded(px(t.shape.radius.min(8.0)))
                            .border_1()
                            .border_color(hsla(t.palette.border_strong))
                            .text_color(hsla(t.palette.text_muted))
                            .child("Right-click here"),
                    )
                    .items([
                        dodai_gpui::MenuItem::new("Copy").shortcut("⌘C"),
                        dodai_gpui::MenuItem::new("Paste").shortcut("⌘V"),
                        dodai_gpui::MenuItem::separator(),
                        dodai_gpui::MenuItem::new("Delete").danger(true),
                    ]),
            )
            .child(dodai_gpui::DropdownMenu::new("dd", "Actions").items([
                dodai_gpui::MenuItem::new("Rename"),
                dodai_gpui::MenuItem::new("Duplicate"),
                dodai_gpui::MenuItem::separator(),
                dodai_gpui::MenuItem::new("Archive").disabled(true),
                dodai_gpui::MenuItem::new("Delete").danger(true),
            ]));
        out.push((
            "Navigation",
            "Popover · Hover card · Context menu · Dropdown menu",
            self.section("Popover · Hover card · Context menu · Dropdown", cx)
                .child(popovers)
                .into_any_element(),
            "Popover · Hover card · Context menu · Dropdown",
        ));
        out
    }

    fn menu_section(&mut self, cx: &mut Context<Self>) -> Vec<Section> {
        vec![(
            "Navigation",
            "Menu · Sub-menu",
            self.section("Menu · Sub-menu", cx)
                .child(Muted::new(
                    "Leading icons, shortcuts, and a sub-menu (hover \"Share\").",
                ))
                .child(
                    dodai_gpui::Menu::new("menu-demo").width(240.0).items([
                        dodai_gpui::MenuItem::new("Edit")
                            .icon(IconName::Edit)
                            .shortcut("⌘E"),
                        dodai_gpui::MenuItem::new("Copy")
                            .icon(IconName::Copy)
                            .shortcut("⌘C"),
                        dodai_gpui::MenuItem::new("Share")
                            .icon(IconName::Heart)
                            .submenu([
                                dodai_gpui::MenuItem::new("Mail"),
                                dodai_gpui::MenuItem::new("Link"),
                                dodai_gpui::MenuItem::new("Export…"),
                            ]),
                        dodai_gpui::MenuItem::separator(),
                        dodai_gpui::MenuItem::new("Delete").danger(true),
                    ]),
                )
                .into_any_element(),
            "Menu · Sub-menu",
        )]
    }

    fn chrome_section(&mut self, cx: &mut Context<Self>) -> Vec<Section> {
        use dodai_gpui::{MenuBar, MenuItem, PropertyGrid, StatusBar};
        let menus = |id: &'static str, n: usize, width: f32| {
            let all: [(&str, &[&str]); 5] = [
                ("File", &["New", "Open", "Save"]),
                ("Edit", &["Undo", "Redo", "Cut", "Copy", "Paste"]),
                ("View", &["Zoom in", "Zoom out"]),
                ("Window", &["Minimise", "Tile"]),
                ("Help", &["Guide", "About"]),
            ];
            all.into_iter()
                .take(n)
                .fold(MenuBar::new(id).width(width), |bar, (title, items)| {
                    bar.menu(title, items.iter().map(|i| MenuItem::new(*i)))
                })
        };
        vec![(
            "Navigation",
            "Menu bar · Status bar · Property grid",
            self.section("Menu bar · Status bar · Property grid", cx)
                .child(Muted::new("Menu bar"))
                .child(menus("mb-wide", 5, 480.0))
                .child(Muted::new(
                    "Squeezed: the titles that do not fit fold into one overflow menu",
                ))
                .child(menus("mb-narrow", 5, 200.0))
                .child(Muted::new("Status bar"))
                .child(
                    StatusBar::new("status")
                        .child("Ready")
                        .child("Ln 12, Col 4")
                        .trailing("UTF-8")
                        .trailing("Rust"),
                )
                .child(Muted::new("Property grid"))
                .child(
                    PropertyGrid::new("props")
                        .row("Name", "Wall-01")
                        .row("Layer", "Structure")
                        .row("Length", "4.20 m")
                        .row("Height", "2.60 m"),
                )
                .into_any_element(),
            "Menu bar · Status bar · Property grid",
        )]
    }

    fn tabs_section(&mut self, cx: &mut Context<Self>) -> Vec<Section> {
        let me = cx.entity();
        let mut out: Vec<Section> = Vec::new();
        let me_tab = me.clone();
        let animation = self.animation;
        let with_animation = move |tabs: Tabs| tabs.animation(animation);
        let picker = self.animation_picker("tabs-animation", cx);
        let tabs = with_animation(Tabs::new("tabs"))
            .items(["Overview", "Activity", "Billing", "Settings"])
            .selected(self.tab)
            .on_select(move |i, _, cx| {
                me_tab.update(cx, |s, cx| {
                    s.tab = i;
                    cx.notify();
                })
            });
        let t = theme_of(cx);
        let mut positions = div().flex().flex_wrap().gap(px(t.spacing.lg));
        for p in dodai_core::TabPosition::ALL {
            let me_pos = me.clone();
            let tabs = with_animation(Tabs::new((
                gpui::ElementId::from("tabs-position"),
                gpui::SharedString::from(p.name()),
            )))
            .items(["Overview", "Activity", "Billing"])
            .selected(self.tab % 3)
            .position(p)
            .on_select(move |i, _, cx| {
                me_pos.update(cx, |s, cx| {
                    s.tab = i;
                    cx.notify();
                })
            });
            let body = div()
                .p(px(t.spacing.sm))
                .child(Muted::new(format!("{} · content", p.name())));
            let frame = div().flex().gap(px(t.spacing.xs));
            let frame = if p.is_vertical() {
                frame
            } else {
                frame.flex_col()
            };
            positions = positions.child(match p {
                dodai_core::TabPosition::Top | dodai_core::TabPosition::Start => {
                    frame.child(tabs).child(body)
                }
                _ => frame.child(body).child(tabs),
            });
        }
        out.push((
            "Navigation",
            "Tabs",
            self.section("Tabs", cx)
                .child(Muted::new("Animation"))
                .child(picker)
                .child(tabs)
                .child(Muted::new("Secondary"))
                .child(
                    with_animation(Tabs::new("tabs-secondary"))
                        .items(["Overview", "Activity", "Billing", "Settings"])
                        .selected(self.tab)
                        .secondary(true),
                )
                .child(Muted::new("Disabled tab (skipped by the arrow keys)"))
                .child(
                    with_animation(Tabs::new("tabs-disabled"))
                        .items([
                            TabItem::new("Overview"),
                            TabItem::new("Activity"),
                            TabItem::new("Billing").disabled(true),
                            TabItem::new("Settings"),
                        ])
                        .selected(self.tab),
                )
                .child(Muted::new("Scrollable"))
                .child(
                    div().w_full().max_w(px(360.0)).child(
                        with_animation(Tabs::new("tabs-scroll"))
                            .items([
                                "Overview", "Activity", "Billing", "Settings", "Contacts", "Gigs",
                                "Archive", "Help",
                            ])
                            .selected(self.tab)
                            .scrollable(true),
                    ),
                )
                .child(Muted::new("With icons"))
                .child(
                    with_animation(Tabs::new("tabs-icons"))
                        .items([
                            TabItem::new("Home").icon(IconName::Home),
                            TabItem::new("Saved").icon(IconName::Heart),
                            TabItem::new("Search").icon(IconName::Search),
                        ])
                        .selected(self.tab % 3),
                )
                .child(Muted::new(format!("active tab: {}", self.tab)))
                .into_any_element(),
            "Tabs",
        ));
        let mut icons = div().flex().flex_col().gap(px(t.spacing.sm));
        for p in dodai_core::IconPlacement::ALL {
            let me_icon = me.clone();
            icons = icons.child(Muted::new(p.name())).child(
                with_animation(Tabs::new((
                    gpui::ElementId::from("tabs-icon"),
                    gpui::SharedString::from(p.name()),
                )))
                .items([
                    TabItem::new("Home").icon(IconName::Home),
                    TabItem::new("Saved").icon(IconName::Heart),
                    TabItem::new("Search").icon(IconName::Search),
                ])
                .selected(self.tab % 3)
                .icon_placement(p)
                .on_select(move |i, _, cx| {
                    me_icon.update(cx, |s, cx| {
                        s.tab = i;
                        cx.notify();
                    })
                }),
            );
        }
        out.push((
            "Navigation",
            "Tabs · Icon",
            self.section("Tabs · Icon", cx)
                .child(Muted::new(
                    "The icon above, below, before or after the label",
                ))
                .child(icons)
                .into_any_element(),
            "Tabs · Icon",
        ));
        out.push((
            "Navigation",
            "Tabs · Position",
            self.section("Tabs · Position", cx)
                .child(Muted::new(
                    "Top, bottom, start and end: the indicator is the edge facing the content",
                ))
                .child(positions)
                .into_any_element(),
            "Tabs · Position",
        ));
        out
    }

    fn tree_section(&mut self, cx: &mut Context<Self>) -> Vec<Section> {
        let t = theme_of(cx);
        let gap = px(t.spacing.lg);
        let col = || {
            div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.sm))
                .flex_1()
                .min_w(px(220.0))
        };
        // Design systems and their themes, as plain data: picking one only selects it here.
        let systems = vec![
            TreeItem::new("Dodai")
                .expanded(true)
                .child(TreeItem::new("Light"))
                .child(TreeItem::new("Dark"))
                .child(TreeItem::new("Ocean"))
                .child(TreeItem::new("Forest")),
            TreeItem::new("Material")
                .child(TreeItem::new("Light"))
                .child(TreeItem::new("Dark")),
            TreeItem::new("Cyberpunk")
                .child(TreeItem::new("Yellow"))
                .child(TreeItem::new("Cyan")),
        ];
        // Three levels of branches (section > group > page); the deepest are leaves.
        let docs = vec![
            TreeItem::new("Getting started")
                .icon(IconName::Home)
                .expanded(true)
                .child(
                    TreeItem::new("Install")
                        .icon(IconName::Folder)
                        .expanded(true)
                        .child(TreeItem::new("Requirements").icon(IconName::Info))
                        .child(TreeItem::new("Feature flags").icon(IconName::Settings)),
                ),
            TreeItem::new("Guides")
                .icon(IconName::Layers)
                .expanded(true)
                .child(
                    TreeItem::new("Theming")
                        .icon(IconName::Folder)
                        .expanded(true)
                        .child(TreeItem::new("Pick a design"))
                        .child(TreeItem::new("Tune shape"))
                        .child(TreeItem::new("Control colour")),
                )
                .child(
                    TreeItem::new("Components")
                        .icon(IconName::Folder)
                        .child(TreeItem::new("Tabs"))
                        .child(TreeItem::new("Tree")),
                ),
            TreeItem::new("Reference").icon(IconName::Code).child(
                TreeItem::new("Tokens")
                    .icon(IconName::Folder)
                    .child(TreeItem::new("Colour"))
                    .child(TreeItem::new("Spacing")),
            ),
        ];
        // One titled card per example: what it shows, then the tree.
        let card = |title: &'static str, note: &'static str, tree: gpui::AnyElement| {
            col()
                .child(Label::new(title))
                .child(Muted::new(note))
                .child(tree)
        };
        let me = cx.entity();
        let (me_toggle, me_pick) = (me.clone(), me);
        let controlled = TreeView::new("tv", self.tree_items.clone())
            .selected(self.tree_sel.clone())
            .on_toggle(move |path, _, cx| {
                me_toggle.update(cx, |s, cx| {
                    if let Some(n) = tree_node_mut(&mut s.tree_items, path) {
                        n.expanded = !n.expanded;
                    }
                    cx.notify();
                })
            })
            .on_select(move |path, _, cx| {
                me_pick.update(cx, |s, cx| {
                    s.tree_sel = Some(path.to_vec());
                    cx.notify();
                })
            });
        let files = vec![
            TreeItem::new("crates").expanded(true).child(
                TreeItem::new("dodai-gpui")
                    .expanded(true)
                    .child(TreeItem::new("tabs.rs"))
                    .child(TreeItem::new("layout.rs")),
            ),
            TreeItem::new("README.md"),
        ];
        vec![(
            "Navigation",
            "Tree",
            self.section("Tree", cx)
                .child(Muted::new(
                    "TreeNavigation folds a branch on click and selects a leaf; it keeps its own state and changes nothing outside itself. Nesting is unlimited and each node can carry an icon.",
                ))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(gap)
                        .child(card(
                            "Three levels, with icons",
                            "Section > group > page.",
                            TreeNavigation::new("tn-docs", docs)
                                .selected(vec![1, 0, 1])
                                .into_any_element(),
                        ))
                        .child(card(
                            "Two levels",
                            "Design systems and their themes.",
                            TreeNavigation::new("tn-systems", systems)
                                .selected(vec![0, 0])
                                .into_any_element(),
                        ))
                        .child(card(
                            "Files",
                            "Folders and files, no icons.",
                            TreeNavigation::new("tn-files", files).into_any_element(),
                        ))
                        .child(card(
                            "TreeView (controlled)",
                            "You own the folded state and the selection.",
                            controlled.into_any_element(),
                        )),
                )
                .into_any_element(),
            "Tree",
        )]
    }

    fn gizmo_section(&mut self, cx: &mut Context<Self>) -> Vec<Section> {
        let t = theme_of(cx);
        let (yaw, pitch) = (self.gizmo_yaw, self.gizmo_pitch);
        let me = cx.entity();
        let (m_select, m_drag, m_home) = (me.clone(), me.clone(), me);
        let gizmo = dodai_gpui::AxisGizmo::new(
            "gizmo",
            dodai_gpui::orientation::Basis::from_orbit(yaw, pitch),
        )
        .on_select(move |axis, _, cx| {
            m_select.update(cx, |s, cx| {
                let (y, p) = axis.view_angles();
                s.gizmo_yaw = y.unwrap_or(s.gizmo_yaw);
                s.gizmo_pitch = p;
                cx.notify();
            })
        })
        .on_drag(move |dx, dy, _, cx| {
            m_drag.update(cx, |s, cx| {
                (s.gizmo_yaw, s.gizmo_pitch) =
                    dodai_gpui::orientation::orbit(s.gizmo_yaw, s.gizmo_pitch, dx, dy);
                cx.notify();
            })
        })
        .on_home(move |_, cx| {
            m_home.update(cx, |s, cx| {
                s.gizmo_yaw = 0.6;
                s.gizmo_pitch = 0.45;
                cx.notify();
            })
        });
        vec![(
            "Navigation",
            "Axis gizmo",
            self.section("Axis gizmo", cx)
                .child(Muted::new(
                    "Orientation widget for a 3D view (Z up). Click a ball to look along that axis, the house to go home, or drag anywhere inside to orbit. Controlled: you give it the camera basis and move your camera in the callbacks.",
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(t.spacing.lg))
                        .child(gizmo)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(t.spacing.xs))
                                .child(Label::new("Camera"))
                                .child(Mono::new(format!("yaw   {:>7.1} deg", yaw.to_degrees())))
                                .child(Mono::new(format!(
                                    "pitch {:>7.1} deg",
                                    pitch.to_degrees()
                                ))),
                        ),
                )
                .into_any_element(),
            "Axis gizmo",
        )]
    }

    fn sidebar_section(&mut self, cx: &mut Context<Self>) -> Vec<Section> {
        let t = theme_of(cx);
        let me = cx.entity();
        let mut out: Vec<Section> = Vec::new();
        out.push((
                "Navigation",
                "Collapsible sidebar",
                self.section("Collapsible sidebar", cx)
                    .child(Muted::new(
                        "ResponsiveShell: drag the edge handle (spring + fling snap), click it, or use the button. Below the breakpoint it becomes a drawer.",
                    ))
                    .child({
                        let demo = self.demo_rail;
                        let m = me.clone();
                        let m2 = me.clone();
                        // "Drafts" has no icon on purpose: collapsed, it shows its first letter.
                        let items = [
                            ("Inbox", Some(dodai_gpui::IconName::Inbox)),
                            ("Drafts", None),
                            ("Sent", Some(dodai_gpui::IconName::Send)),
                            ("Archive", Some(dodai_gpui::IconName::Archive)),
                        ];
                        let mut side = div()
                            .flex()
                            .flex_col()
                            .gap(px(t.spacing.xs))
                            .p(px(t.spacing.sm))
                            .child(
                                Button::new("demo-rail-btn", if demo { "»" } else { "« Collapse" })
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_, _, cx| {
                                        m2.update(cx, |s, cx| {
                                            s.demo_rail = !s.demo_rail;
                                            cx.notify()
                                        })
                                    }),
                            );
                        for (i, (name, icon)) in items.into_iter().enumerate() {
                            let mut row = ListItem::new(("demo-li", i), name).collapsed(demo);
                            if let Some(g) = icon {
                                row = row.icon(g);
                            }
                            side = side.child(row);
                        }
                        div()
                            .relative()
                            .h(px(220.0))
                            .w_full()
                            .overflow_hidden()
                            .border_1()
                            .border_color(dodai_gpui::hsla(t.palette.border))
                            .child(
                                ResponsiveShell::new("demo-shell")
                                    .breakpoint(0.0)
                                    .sidebar_width(200.0)
                                    .rail_width(64.0)
                                    .sidebar(side)
                                    .collapsed(demo)
                                    .on_collapse(move |c, _, cx| {
                                        m.update(cx, |s, cx| {
                                            s.demo_rail = c;
                                            cx.notify()
                                        })
                                    })
                                    .content(
                                        div()
                                            .p(px(t.spacing.md))
                                            .child(Muted::new("Content area follows the sidebar width.")),
                                    ),
                            )
                    })
                    .into_any_element(),
                "Collapsible sidebar",
            ));
        out
    }

    fn strips_section(&mut self, cx: &mut Context<Self>) -> Vec<Section> {
        let t = theme_of(cx);
        let me = cx.entity();
        let gap = px(t.spacing.md);
        let mut out: Vec<Section> = Vec::new();
        let sel_me = me.clone();
        let strips = div()
            .flex()
            .flex_col()
            .gap(gap)
            .child(
                div().flex().child(
                    Segmented::new("seg", ["Day", "Week", "Month"])
                        .selected(self.group_sel)
                        .on_select(move |i, _, cx| {
                            sel_me.update(cx, |s, cx| {
                                s.group_sel = i;
                                cx.notify()
                            })
                        }),
                ),
            )
            .child(Breadcrumb::new("crumbs", ["Home", "Library", "Data"]))
            .child(Pagination::new("pages", 5, 20))
            .child(Stepper::new(["Account", "Profile", "Done"], 1))
            .child(
                Accordion::new("acc")
                    .item("What is Dodai?", "A themeable design system for Rust UIs.")
                    .item(
                        "Does it support Material 3?",
                        "Yes, tonal roles, shapes and state layers.",
                    )
                    .expanded([0]),
            );
        out.push((
            "Navigation",
            "Segmented · Breadcrumb · Pagination · Stepper",
            self.section("Segmented · Breadcrumb · Pagination · Stepper", cx)
                .child(strips)
                .into_any_element(),
            "Segmented · Breadcrumb · Pagination · Stepper",
        ));
        out
    }

    fn carousel_section(&mut self, cx: &mut Context<Self>) -> Vec<Section> {
        let t = theme_of(cx);
        let gap = px(t.spacing.md);
        let mut out: Vec<Section> = Vec::new();
        let tile = |c: dodai_core::Color, label: &'static str| {
            div()
                .h(px(120.0))
                .w_full()
                .rounded(px(t.role_shape(dodai_core::ShapeRole::Carousel).radius))
                .bg(hsla(c))
                .p(px(t.spacing.md))
                .whitespace_nowrap()
                .overflow_hidden()
                .text_color(hsla(t.on(c)))
                .child(label)
        };
        let r = &t.palette.roles;
        let carousel = Carousel::new("car")
            .visible(3)
            .fill(true)
            .selected(self.group_sel)
            .item(tile(r.primary_container, "Primary"))
            .item(tile(r.secondary_container, "Secondary"))
            .item(tile(r.tertiary_container, "Tertiary"))
            .item(tile(r.surface_container_high, "Surface"))
            .item(tile(r.error_container, "Error"));
        let mut layouts = div().flex().flex_col().gap(gap).child(carousel);
        for (name, l) in [
            ("Multi-browse", dodai_gpui::CarouselLayout::MultiBrowse),
            ("Hero", dodai_gpui::CarouselLayout::Hero),
            (
                "Center-aligned hero",
                dodai_gpui::CarouselLayout::CenterHero,
            ),
        ] {
            let mut c = Carousel::new(name)
                .layout(l)
                .fill(true)
                .item_height(140.0)
                .selected(self.group_sel);
            for (col, label) in [
                (r.primary_container, "Primary"),
                (r.secondary_container, "Secondary"),
                (r.tertiary_container, "Tertiary"),
                (r.surface_container_high, "Surface"),
                (r.error_container, "Error"),
            ] {
                c = c.item(tile(col, label).h_full());
            }
            layouts = layouts.child(Muted::new(name)).child(c);
        }
        out.push((
            "Navigation",
            "Carousel",
            self.section("Carousel", cx)
                .child(layouts)
                .into_any_element(),
            "Carousel",
        ));
        let page = |c: dodai_core::Color, label: &'static str| {
            div()
                .w(px(300.0))
                .h(px(140.0))
                .rounded(px(t.role_shape(dodai_core::ShapeRole::Carousel).radius))
                .bg(hsla(c))
                .p(px(t.spacing.md))
                .text_color(hsla(t.on(c)))
                .child(label)
        };
        let stack = dodai_gpui::SnapStack::new("snap-stack")
            .height(140.0)
            .arrows(true)
            .item(page(r.primary_container, "Page one"))
            .item(page(r.secondary_container, "Page two"))
            .item(page(r.tertiary_container, "Page three"))
            .item(page(r.error_container, "Page four"));
        out.push((
            "Navigation",
            "Snap stack",
            self.section("Snap stack", cx)
                .child(Muted::new(
                    "Scroll the wheel or swipe vertically over the stack to turn a page, or use the chevrons; \
                     at either end the scroll passes on to the page.",
                ))
                .child(div().w(px(320.0)).child(stack))
                .into_any_element(),
            "Snap stack · Vertical pages · Scroll pages",
        ));
        out
    }

    fn overlay_section(&mut self, cx: &mut Context<Self>) -> Vec<Section> {
        let t = theme_of(cx);
        let me = cx.entity();
        let gap = px(t.spacing.md);
        let mut out: Vec<Section> = Vec::new();
        // Overlays shown inside a frame: they are absolutely positioned against their parent.
        let frame = |h: f32| {
            div()
                .relative()
                .h(px(h))
                .w_full()
                .overflow_hidden()
                .border_1()
                .border_color(dodai_gpui::hsla(t.palette.border))
                .p(px(t.spacing.md))
                .child(Muted::new("Page content behind the overlay."))
        };
        let dialog = frame(300.0).child(Dialog::new(
            "ov-dialog",
            DialogCard::new("Discard draft?")
                .icon(IconName::Heart)
                .width(360.0)
                .child(Muted::new(
                    "Your unsent message will be lost. This cannot be undone.",
                ))
                .action(Button::new("dg-cancel", "Cancel").variant(ButtonVariant::Ghost))
                .action(Button::new("dg-ok", "Discard").variant(ButtonVariant::Ghost)),
        ));
        let bottom = frame(260.0).child(
            BottomSheet::new("ov-bottom")
                .title("Share")
                .height(150.0)
                .child(Muted::new("Copy link · Message · Mail")),
        );
        let side = frame(260.0).child(
            SideSheet::new("ov-side", "Filters")
                .width(240.0)
                .child(Muted::new("Date range · Owner · Status")),
        );
        let modal_drawer = frame(260.0).child(
            dodai_gpui::ModalDrawer::new("ov-drawer").items(self.nav_items(&me, "ov-drawer-item")),
        );
        out.push((
            "Navigation",
            "Modal navigation drawer",
            self.section("Modal navigation drawer", cx)
                .child(Muted::new(
                    "Scrim + drawer from the edge; picking an item dismisses.",
                ))
                .child(modal_drawer)
                .into_any_element(),
            "Modal navigation drawer",
        ));
        out.push((
            "Navigation",
            "Dialog · Bottom sheet · Side sheet",
            self.section("Dialog · Bottom sheet · Side sheet", cx)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(gap)
                        .child(dialog)
                        .child(bottom)
                        .child(side),
                )
                .into_any_element(),
            "Dialog · Bottom sheet · Side sheet",
        ));
        out
    }

    fn app_bar_section(&mut self, cx: &mut Context<Self>) -> Vec<Section> {
        let t = theme_of(cx);
        let gap = px(t.spacing.md);
        let col = || div().flex().flex_col().gap(gap);
        let mut out: Vec<Section> = Vec::new();
        let bar = |t: TopAppBar| {
            t.leading("☰")
                .child(IconButton::new("ab-a", "⌕").icon(IconName::Search))
                .child(IconButton::new("ab-b", "⋮").icon(IconName::Dots))
        };
        let family = dodai_gpui::family_title(t.meta.family);
        let labelled = |name: &'static str, el: gpui::AnyElement| {
            col().gap(px(4.0)).child(Muted::new(name)).child(el)
        };
        out.push((
            "Navigation",
            "App bars",
            self.section("App bars", cx)
                .child(
                    col()
                        .child(labelled(
                            "Center-aligned",
                            bar(TopAppBar::new(family.clone())
                                .size(dodai_gpui::AppBarSize::CenterAligned))
                            .into_any_element(),
                        ))
                        .child(labelled(
                            "Small",
                            bar(TopAppBar::new(family.clone())).into_any_element(),
                        ))
                        .child(labelled(
                            "Small · scrolled",
                            bar(TopAppBar::new(family.clone()).scrolled(true)).into_any_element(),
                        ))
                        .child(
                            labelled(
                                "Medium",
                                bar(TopAppBar::new(family.clone())
                                    .size(dodai_gpui::AppBarSize::Medium))
                                .into_any_element(),
                            ),
                        )
                        .child(labelled(
                            "Large",
                            bar(TopAppBar::new(family.clone()).size(dodai_gpui::AppBarSize::Large))
                                .into_any_element(),
                        ))
                        .child(labelled(
                            "Large · collapsing (50 %)",
                            bar(TopAppBar::new(family.clone())
                                .size(dodai_gpui::AppBarSize::Large)
                                .collapse(0.5)
                                .scrolled(true))
                            .into_any_element(),
                        ))
                        .child(labelled(
                            "Bottom",
                            dodai_gpui::BottomAppBar::new()
                                .child(IconButton::new("bb-1", "✎").icon(IconName::Edit))
                                .child(IconButton::new("bb-2", "♥").icon(IconName::Heart))
                                .child(IconButton::new("bb-3", "⋮").icon(IconName::Dots))
                                .trailing(Fab::new("bb-fab", "+").icon(IconName::Plus))
                                .into_any_element(),
                        )),
                )
                .into_any_element(),
            "App bars",
        ));
        out
    }

    fn structure_section(&mut self, cx: &mut Context<Self>) -> Vec<Section> {
        let t = theme_of(cx);
        let me = cx.entity();
        let gap = px(t.spacing.md);
        let row = || div().flex().flex_wrap().items_center().gap(gap);
        let mut out: Vec<Section> = Vec::new();
        let structure = div()
            .flex()
            .flex_col()
            .gap(gap)
            .child(
                TopAppBar::new(dodai_gpui::family_title(t.meta.family))
                    .leading("☰")
                    .child(IconButton::new("ab-search", "⌕").icon(IconName::Search))
                    .child(IconButton::new("ab-more", "⋮").icon(IconName::Dots)),
            )
            .child(SearchBar::new("search-bar").placeholder("Search the net…"))
            .child(
                row()
                    .child(
                        IconButton::new("ib1", "♥")
                            .icon(IconName::Heart)
                            .selected(true),
                    )
                    .child(
                        IconButton::new("ib2", "♥")
                            .icon(IconName::Heart)
                            .selected(false),
                    )
                    .child(IconButton::new("ib3", "✎").icon(IconName::Edit))
                    .child(
                        IconButton::new("ib4", "✎")
                            .icon(IconName::Edit)
                            .disabled(true),
                    )
                    .child(
                        Fab::new("fab-s", "+")
                            .icon(IconName::Plus)
                            .size(FabSize::Small),
                    )
                    .child(Fab::new("fab", "+").icon(IconName::Plus))
                    .child(dodai_gpui::FabMenu::new("fab-menu", IconName::Plus).items([
                        (IconName::Edit, "Compose"),
                        (IconName::Copy, "Duplicate"),
                        (IconName::Heart, "Save"),
                    ]))
                    .child(
                        Fab::new("fab-l", "+")
                            .icon(IconName::Plus)
                            .size(FabSize::Large),
                    )
                    .child(
                        Fab::new("fab-x", "✎")
                            .icon(IconName::Edit)
                            .extended("Compose"),
                    ),
            )
            .child(
                row()
                    .items_start()
                    .child(
                        div().flex_1().min_w(px(220.0)).child(
                            Card::new(CardVariant::Elevated)
                                .headline("Elevated")
                                .supporting("Raised surface."),
                        ),
                    )
                    .child(
                        div().flex_1().min_w(px(220.0)).child(
                            Card::new(CardVariant::Filled)
                                .headline("Filled")
                                .supporting("Flat raised surface."),
                        ),
                    )
                    .child(
                        div().flex_1().min_w(px(220.0)).child(
                            Card::new(CardVariant::Outlined)
                                .headline("Outlined")
                                .supporting("Border only."),
                        ),
                    ),
            )
            .child(
                self.nav_items(&me, "nav-bar")
                    .into_iter()
                    .fold(dodai_gpui::NavigationBar::new(), |bar, it| bar.item(it)),
            )
            .child(
                row()
                    .items_start()
                    .child(
                        self.nav_items(&me, "nav-rail").into_iter().fold(
                            dodai_gpui::NavigationRail::new().header(
                                Fab::new("rail-fab", "+")
                                    .icon(IconName::Edit)
                                    .size(FabSize::Small),
                            ),
                            |rail, it| rail.item(it),
                        ),
                    )
                    .child(
                        div().w_full().max_w(px(320.0)).child(
                            self.nav_items(&me, "nav-drawer")
                                .into_iter()
                                .fold(dodai_gpui::NavigationDrawer::new(), |d, it| d.item(it)),
                        ),
                    ),
            );
        out.push((
            "Navigation",
            "App bar · Cards · FAB · Navigation",
            self.section("App bar · Cards · FAB · Navigation", cx)
                .child(structure)
                .into_any_element(),
            "App bar · Cards · FAB · Navigation",
        ));
        out
    }
}

/// The node at `path`, mutably.
fn tree_node_mut<'a>(items: &'a mut [TreeItem], path: &[usize]) -> Option<&'a mut TreeItem> {
    let (first, rest) = path.split_first()?;
    let it = items.get_mut(*first)?;
    if rest.is_empty() {
        Some(it)
    } else {
        tree_node_mut(&mut it.children, rest)
    }
}
