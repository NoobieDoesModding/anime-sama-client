//! Native, self-sizing catalogue rows for the modern client.
use super::*;

#[repr(C)]
pub(super) struct Size(pub f64, pub f64);
// SAFETY: CGSize is a pair of CGFloat on arm64.
unsafe impl Encode for Size {
    const ENCODING: Encoding = Encoding::Struct("CGSize", &[Encoding::Double, Encoding::Double]);
}

#[repr(C)]
struct Point(f64, f64);
// SAFETY: CGPoint is a pair of CGFloat on arm64.
unsafe impl Encode for Point {
    const ENCODING: Encoding = Encoding::Struct("CGPoint", &[Encoding::Double, Encoding::Double]);
}

fn view(cls: &AnyClass) -> Id {
    unsafe {
        let v: Id = msg_send![cls, new];
        msg_send![v, autorelease]
    }
}
pub(super) fn font(family: &str, pt: f64) -> Id {
    unsafe {
        let f: Id = msg_send![class!(UIFont),fontWithName:ns(family),size:pt];
        if f.is_null() {
            msg_send![class!(UIFont),boldSystemFontOfSize:pt]
        } else {
            f
        }
    }
}
pub(super) fn rounded(v: Id, radius: f64) {
    unsafe {
        let layer: Id = msg_send![v, layer];
        let _: () = msg_send![layer,setCornerRadius:radius];
        let _: () = msg_send![v,setClipsToBounds:Bool::YES];
    }
}
fn fill(parent: Id, child: Id, vertical: f64, horizontal: f64) {
    unsafe {
        add(parent, child);
        pin(
            anchor!(child, leadingAnchor),
            anchor!(parent, leadingAnchor),
            horizontal,
        );
        pin(
            anchor!(child, trailingAnchor),
            anchor!(parent, trailingAnchor),
            -horizontal,
        );
        pin(
            anchor!(child, topAnchor),
            anchor!(parent, topAnchor),
            vertical,
        );
        pin(
            anchor!(child, bottomAnchor),
            anchor!(parent, bottomAnchor),
            -vertical,
        );
    }
}
fn label(text: &str, pt: f64, tint: &str) -> Id {
    unsafe {
        let l = view(class!(UILabel));
        let _: () = msg_send![l,setFont:font("Lato-Bold",pt)];
        let _: () = msg_send![l,setTextColor:color(tint)];
        let _: () = msg_send![l,setText:ns(text)];
        let _: () = msg_send![l,setLineBreakMode:4isize];
        l
    }
}
fn control(vc: Id, name: &str, action: Sel) -> Id {
    unsafe {
        let b: Id = msg_send![class!(UIButton),buttonWithType:0isize];
        let _: () = msg_send![b,setAccessibilityLabel:ns(name)];
        let _: () = msg_send![b,addTarget:vc,action:action,forControlEvents:64usize];
        b
    }
}
pub(super) fn bind_header() -> Id {
    unsafe {
        let logo = view(class!(UIImageView));
        let source: Id = msg_send![class!(UIImage),imageNamed:ns("Brand")];
        if !source.is_null() {
            let image: Id = msg_send![source,imageWithRenderingMode:2isize];
            let _: () = msg_send![logo,setImage:image];
        }
        let _: () = msg_send![logo,setContentMode:1isize];
        size(anchor!(logo, heightAnchor), 35.);
        let width: Id = msg_send![anchor!(logo,widthAnchor),constraintEqualToConstant:35f64];
        let _: () = msg_send![width,setPriority:999f32];
        let _: () = msg_send![width,setActive:Bool::YES];
        logo
    }
}
pub(super) fn tab(vc: Id, name: &str, symbol: &str, action: Sel) -> Id {
    unsafe {
        let b = control(vc, name, action);
        let icon = view(class!(UIImageView));
        let img: Id = msg_send![class!(UIImage),systemImageNamed:ns(symbol)];
        let _: () = msg_send![icon,setImage:img];
        let _: () = msg_send![icon,setContentMode:1isize];
        add(b, icon);
        pin(anchor!(icon, centerXAnchor), anchor!(b, centerXAnchor), 0.);
        pin(anchor!(icon, topAnchor), anchor!(b, topAnchor), 8.);
        size(anchor!(icon, widthAnchor), 22.);
        size(anchor!(icon, heightAnchor), 22.);
        let caption = label(name, 12., palette().ink);
        let _: () = msg_send![caption,setTag:90isize];
        let _: () = msg_send![caption,setTextAlignment:1isize];
        let _: () = msg_send![caption,setAdjustsFontSizeToFitWidth:Bool::YES];
        let _: () = msg_send![caption,setMinimumScaleFactor:0.72f64];
        add(b, caption);
        pin(
            anchor!(caption, leadingAnchor),
            anchor!(b, leadingAnchor),
            2.,
        );
        pin(
            anchor!(caption, trailingAnchor),
            anchor!(b, trailingAnchor),
            -2.,
        );
        pin(anchor!(caption, topAnchor), anchor!(icon, bottomAnchor), 3.);
        b
    }
}

fn current_row(i: usize) -> Option<Panel> {
    APP.with_borrow(|a| {
        let Action::Panel(panel) = &a.pages.last()?.1.get(i)?.2 else {
            return None;
        };
        Some(panel.clone())
    })
}

fn open(item: &Card) {
    if APP.with_borrow(|a| a.busy) {
        return;
    }
    if let Some(url) = &item.scan {
        unsafe {
            let target: Id = msg_send![class!(NSURL),URLWithString:ns(url.as_str())];
            let app: Id = msg_send![class!(UIApplication), sharedApplication];
            let options: Id = msg_send![class!(NSDictionary), dictionary];
            if !target.is_null() {
                let _: () = msg_send![app,openURL:target,options:options,completionHandler:null_mut::<c_void>()];
            }
        }
    } else {
        perform(item.details());
    }
}

extern "C-unwind" fn tap(_: Id, _: Sel, sender: Id) {
    let raw: isize = unsafe { msg_send![sender, tag] };
    let tag = raw.unsigned_abs();
    match current_row(tag / 2) {
        Some(Panel::Featured(cards, index)) => {
            if let Some(card) = cards.get(index) {
                open(card)
            }
        }
        Some(Panel::Pair(cards)) => {
            if let Some(card) = cards.get(tag % 2) {
                open(card)
            }
        }
        _ => {}
    }
}

extern "C-unwind" fn previous(vc: Id, _: Sel, sender: Id) {
    let i: usize = unsafe { msg_send![sender, tag] };
    let changed = APP.with_borrow_mut(|a| {
        if a.busy || a.controller != vc {
            return false;
        }
        if let Some(row) = a.pages.last_mut().and_then(|p| p.1.get_mut(i))
            && matches!(row.2, Action::Panel(Panel::Featured(..)))
        {
            catalogue::reverse(row);
            return true;
        }
        false
    });
    if changed {
        render();
    }
}

extern "C-unwind" fn next(vc: Id, _: Sel, sender: Id) {
    let i: usize = unsafe { msg_send![sender, tag] };
    let changed = APP.with_borrow_mut(|a| {
        if a.busy || a.controller != vc {
            return false;
        }
        if let Some(row) = a.pages.last_mut().and_then(|p| p.1.get_mut(i))
            && matches!(row.2, Action::Panel(Panel::Featured(..)))
        {
            catalogue::advance(row);
            return true;
        }
        false
    });
    if !changed {
        return;
    }
    unsafe {
        let table: Id = msg_send![vc, tableView];
        let path: Id = msg_send![class!(NSIndexPath),indexPathForRow:i as isize,inSection:0isize];
        let paths: Id = msg_send![class!(NSArray),arrayWithObject:path];
        let _: () = msg_send![table,reloadRowsAtIndexPaths:paths,withRowAnimation:5isize];
    }
}

// Using the gradient as the view's backing layer makes it resize with Auto Layout.
extern "C-unwind" fn layer_class(_: &'static AnyClass, _: Sel) -> &'static AnyClass {
    class!(CAGradientLayer)
}
fn shade(horizontal: bool) -> Id {
    unsafe {
        let v = view(class!(AnimeShade));
        let layer: Id = msg_send![v, layer];
        let colors: Id = msg_send![class!(NSMutableArray), array];
        let base = color(palette().hero);
        let stops = if horizontal {
            [1., 0.93, 0.72, 0.06]
        } else {
            [0.06, 0.18, 0.78, 1.]
        };
        for alpha in stops {
            let tinted: Id = msg_send![base,colorWithAlphaComponent:alpha];
            let cg: Id = msg_send![tinted, CGColor];
            let _: () = msg_send![colors,addObject:cg];
        }
        let _: () = msg_send![layer,setColors:colors];
        if horizontal {
            let _: () = msg_send![layer,setStartPoint:Point(0.,0.5)];
            let _: () = msg_send![layer,setEndPoint:Point(1.,0.5)];
        }
        v
    }
}

fn banner(
    parent: Id,
    i: usize,
    name: &str,
    hint: &str,
    image: Option<&Url>,
    counter: Option<(usize, usize)>,
) {
    let vc = APP.with_borrow(|a| a.controller);
    let p = palette();
    unsafe {
        let canvas = view(class!(UIView));
        let _: () = msg_send![canvas,setBackgroundColor:color(p.hero)];
        fill(parent, canvas, 6., 16.);
        rounded(canvas, 22.);
        let art = view(class!(UIImageView));
        let _: () = msg_send![art,setContentMode:2isize];
        fill(canvas, art, 0., 0.);
        covers::bind(art, image, true);
        fill(canvas, shade(counter.is_some()), 0., 0.);
        let stack = view(class!(UIStackView));
        let _: () = msg_send![stack,setAxis:1isize];
        let _: () = msg_send![stack,setAlignment:1isize];
        let _: () = msg_send![stack,setSpacing:7f64];
        add(canvas, stack);
        pin(
            anchor!(stack, leadingAnchor),
            anchor!(canvas, leadingAnchor),
            18.,
        );
        let mut bottom = 14.;
        if let Some((pos, total)) = counter {
            let eyebrow = label(
                &format!("À L’AFFICHE    {} / {total}", pos + 1),
                12.,
                p.glow,
            );
            let _: () = msg_send![stack,addArrangedSubview:eyebrow];
            pin(
                anchor!(stack, trailingAnchor),
                anchor!(canvas, trailingAnchor),
                -66.,
            );
            pin(
                anchor!(stack, centerYAnchor),
                anchor!(canvas, centerYAnchor),
                0.,
            );
            size(anchor!(canvas, heightAnchor), 224.);
        } else {
            pin(
                anchor!(stack, trailingAnchor),
                anchor!(canvas, trailingAnchor),
                -18.,
            );
            size(anchor!(canvas, heightAnchor), 198.);
            bottom = 18.;
            pin(
                anchor!(stack, bottomAnchor),
                anchor!(canvas, bottomAnchor),
                -bottom,
            );
        }
        let title = label(name, 35., "#FFFFFF");
        let _: () = msg_send![title,setFont:font("BebasNeue-Regular",35.)];
        let _: () = msg_send![title,setNumberOfLines:2isize];
        let _: () = msg_send![stack,addArrangedSubview:title];
        pin(anchor!(title, widthAnchor), anchor!(stack, widthAnchor), 0.);
        if !hint.is_empty() {
            let subtitle = label(hint, 13., "#FFFFFF");
            let _: () = msg_send![stack,addArrangedSubview:subtitle];
            pin(
                anchor!(subtitle, widthAnchor),
                anchor!(stack, widthAnchor),
                0.,
            );
        }
        if let Some((_, total)) = counter {
            let pill = label("Voir la fiche  ›", 15., p.hero);
            let _: () = msg_send![pill,setTextAlignment:1isize];
            let _: () = msg_send![pill,setBackgroundColor:color(p.glow)];
            rounded(pill, 14.);
            size(anchor!(pill, heightAnchor), 44.);
            size(anchor!(pill, widthAnchor), 134.);
            let _: () = msg_send![stack,addArrangedSubview:pill];
            let hit = control(vc, &format!("Voir la fiche de {name}"), sel!(openCard:));
            let _: () = msg_send![hit,setTag:(i*2) as isize];
            fill(canvas, hit, 0., 0.);
            if total > 1 {
                let previous = icon_button(
                    vc,
                    "Sélection précédente",
                    "chevron.left",
                    sel!(previousFeature:),
                );
                let _: () = msg_send![previous,setTag:i as isize];
                let _: () = msg_send![previous,setBackgroundColor:color(p.glow)];
                let _: () = msg_send![previous,setTintColor:color(p.hero)];
                add(canvas, previous);
                pin(
                    anchor!(previous, trailingAnchor),
                    anchor!(canvas, trailingAnchor),
                    -68.,
                );
                pin(
                    anchor!(previous, bottomAnchor),
                    anchor!(canvas, bottomAnchor),
                    -bottom,
                );
                let b = icon_button(
                    vc,
                    "Sélection suivante",
                    "chevron.right",
                    sel!(nextFeature:),
                );
                let _: () = msg_send![b,setTag:i as isize];
                let _: () = msg_send![b,setBackgroundColor:color(p.glow)];
                let _: () = msg_send![b,setTintColor:color(p.hero)];
                add(canvas, b);
                pin(
                    anchor!(b, trailingAnchor),
                    anchor!(canvas, trailingAnchor),
                    -12.,
                );
                pin(
                    anchor!(b, bottomAnchor),
                    anchor!(canvas, bottomAnchor),
                    -bottom,
                );
            }
        }
    }
}

fn populate(parent: Id, card: &Card) {
    unsafe {
        let p = palette();
        let mut art: Id = msg_send![parent,viewWithTag:101isize];
        if art.is_null() {
            art = view(class!(UIImageView));
            let _: () = msg_send![art,setTag:101isize];
            let _: () = msg_send![art,setContentMode:2isize];
            rounded(art, 14.);
            add(parent, art);
            pin(anchor!(art, topAnchor), anchor!(parent, topAnchor), 0.);
            pin(
                anchor!(art, leadingAnchor),
                anchor!(parent, leadingAnchor),
                0.,
            );
            pin(
                anchor!(art, trailingAnchor),
                anchor!(parent, trailingAnchor),
                0.,
            );
            let ratio: Id = msg_send![anchor!(art,heightAnchor),constraintEqualToAnchor:anchor!(art,widthAnchor),multiplier:0.5625f64];
            let _: () = msg_send![ratio,setActive:Bool::YES];
            let mut last = art;
            for (tag, pt, space) in [(102isize, 15., 6.), (103isize, 13., 2.)] {
                let line = label("", pt, p.ink);
                let _: () = msg_send![line,setTag:tag];
                add(parent, line);
                pin(anchor!(line, topAnchor), anchor!(last, bottomAnchor), space);
                pin(
                    anchor!(line, leadingAnchor),
                    anchor!(parent, leadingAnchor),
                    0.,
                );
                pin(
                    anchor!(line, trailingAnchor),
                    anchor!(parent, trailingAnchor),
                    0.,
                );
                size(anchor!(line, heightAnchor), pt + 4.);
                last = line;
            }
        }
        let title: Id = msg_send![parent,viewWithTag:102isize];
        let subtitle: Id = msg_send![parent,viewWithTag:103isize];
        let _: () = msg_send![title,setText:ns(&card.name)];
        let _: () = msg_send![title,setTextColor:color(p.ink)];
        let _: () = msg_send![subtitle,setText:ns(&card.hint)];
        let _: () = msg_send![subtitle,setTextColor:color(p.accent)];
        let _: () = msg_send![art,setBackgroundColor:color(p.panel)];
        covers::bind(art, card.image.as_ref(), false);
        if card.image.is_none() {
            let brand: Id = msg_send![class!(UIImage),imageNamed:ns("Brand")];
            let _: () = msg_send![art,setImage:brand];
            let _: () = msg_send![art,setContentMode:1isize];
        } else {
            let _: () = msg_send![art,setContentMode:2isize];
        }
    }
}
fn columns(parent: Id) -> Id {
    unsafe {
        let stack = view(class!(UIStackView));
        let _: () = msg_send![stack,setDistribution:1isize];
        let _: () = msg_send![stack,setSpacing:12f64];
        fill(parent, stack, 6., 16.);
        stack
    }
}

fn pair(parent: Id, i: usize, cards: &[Card]) {
    let vc = APP.with_borrow(|a| a.controller);
    unsafe {
        let mut stack: Id = msg_send![parent,viewWithTag:900isize];
        if stack.is_null() {
            stack = columns(parent);
            let _: () = msg_send![stack,setTag:900isize];
            for _ in 0..2 {
                let b = control(vc, "", sel!(openCard:));
                let _: () = msg_send![stack,addArrangedSubview:b];
            }
        }
        let buttons: Id = msg_send![stack, arrangedSubviews];
        for j in 0..2 {
            let b: Id = msg_send![buttons,objectAtIndex:j as usize];
            let _: () = msg_send![b,setUserInteractionEnabled:Bool::new(j<cards.len())];
            let _: () = msg_send![b,setAlpha:if j<cards.len(){1f64}else{0f64}];
            let Some(card) = cards.get(j) else {
                continue;
            };
            let _: () =
                msg_send![b,setAccessibilityLabel:ns(&format!("{} {}",card.name,card.hint))];
            // Use negative values so the button can never shadow its subview tags.
            let _: () = msg_send![b,setTag:-((i*2+j) as isize)];
            let line: Id = msg_send![b,viewWithTag:103isize];
            populate(b, card);
            if line.is_null() {
                let line: Id = msg_send![b,viewWithTag:103isize];
                pin(anchor!(b, bottomAnchor), anchor!(line, bottomAnchor), 0.);
            }
        }
    }
}

extern "C-unwind" fn choose_theme(_: Id, _: Sel, sender: Id) {
    let id: isize = unsafe { msg_send![sender, tag] };
    perform(Action::Theme(theme::preference(id)));
}

fn themes(parent: Id, choices: &[(u8, String)]) {
    let vc = APP.with_borrow(|a| a.controller);
    let p = palette();
    let stack = columns(parent);
    unsafe {
        for (id, name) in choices {
            let active =
                appearance::preview(&Action::Theme(*id)).is_some_and(|(_, selected)| selected);
            let b = control(vc, name, sel!(chooseTheme:));
            let _: () = msg_send![b,setTag:isize::from(*id)];
            if active {
                let layer: Id = msg_send![b, layer];
                let stroke: Id = msg_send![color(p.accent), CGColor];
                let _: () = msg_send![layer,setBorderColor:stroke];
                let _: () = msg_send![layer,setBorderWidth:2f64];
            }
            let _: () = msg_send![b,setAccessibilityTraits:if active {9u64}else{1u64}];
            let _: () = msg_send![b,setBackgroundColor:color(if active {p.panel}else{p.surface})];
            rounded(b, 16.);
            let _: () = msg_send![stack,addArrangedSubview:b];
            let art = view(class!(UIImageView));
            let _: () = msg_send![art,setImage:appearance::image(*id)];
            let _: () = msg_send![art,setContentMode:2isize];
            rounded(art, 12.);
            add(b, art);
            pin(anchor!(art, leadingAnchor), anchor!(b, leadingAnchor), 6.);
            pin(
                anchor!(art, trailingAnchor),
                anchor!(b, trailingAnchor),
                -6.,
            );
            pin(anchor!(art, topAnchor), anchor!(b, topAnchor), 6.);
            let ratio: Id = msg_send![anchor!(art,heightAnchor),constraintEqualToAnchor:anchor!(art,widthAnchor),multiplier:0.5f64];
            let _: () = msg_send![ratio,setActive:Bool::YES];
            let text = if active {
                format!("✓  {name}")
            } else {
                name.clone()
            };
            let caption = label(&text, 15., if active { p.accent } else { p.ink });
            let _: () = msg_send![caption,setTextAlignment:1isize];
            let _: () = msg_send![caption,setAdjustsFontSizeToFitWidth:Bool::YES];
            add(b, caption);
            pin(anchor!(caption, topAnchor), anchor!(art, bottomAnchor), 0.);
            pin(
                anchor!(caption, leadingAnchor),
                anchor!(b, leadingAnchor),
                5.,
            );
            pin(
                anchor!(caption, trailingAnchor),
                anchor!(b, trailingAnchor),
                -5.,
            );
            pin(anchor!(caption, bottomAnchor), anchor!(b, bottomAnchor), 0.);
            size(anchor!(caption, heightAnchor), 38.);
        }
    }
}

// Recycler cells are requested by UIKit only when their shelf scrolls into view.
extern "C-unwind" fn count_items(_: Id, _: Sel, collection: Id, _: isize) -> isize {
    let i: usize = unsafe { msg_send![collection, tag] };
    if let Some(Panel::Shelf(cards)) = current_row(i) {
        cards.len() as isize
    } else {
        0
    }
}
extern "C-unwind" fn item(_: Id, _: Sel, collection: Id, path: Id) -> Id {
    unsafe {
        let cell: Id = msg_send![collection,dequeueReusableCellWithReuseIdentifier:ns("card"),forIndexPath:path];
        let i: usize = msg_send![collection, tag];
        let j: usize = msg_send![path, item];
        if let Some(Panel::Shelf(cards)) = current_row(i)
            && let Some(card) = cards.get(j)
        {
            let content: Id = msg_send![cell, contentView];
            populate(content, card);
            let _: () = msg_send![cell,setIsAccessibilityElement:Bool::YES];
            let _: () =
                msg_send![cell,setAccessibilityLabel:ns(&format!("{} {}",card.name,card.hint))];
            let _: () = msg_send![cell,setAccessibilityTraits:1u64];
        }
        cell
    }
}
extern "C-unwind" fn select_item(_: Id, _: Sel, collection: Id, path: Id) {
    unsafe {
        let i: usize = msg_send![collection, tag];
        let j: usize = msg_send![path, item];
        let _: () = msg_send![collection,deselectItemAtIndexPath:path,animated:Bool::NO];
        if let Some(Panel::Shelf(cards)) = current_row(i)
            && let Some(card) = cards.get(j)
        {
            open(card);
        }
    }
}

fn shelf(table: Id, parent: Id, i: usize, name: &str) {
    let vc = APP.with_borrow(|a| a.controller);
    let p = palette();
    unsafe {
        let heading = label(name, 21., p.ink);
        add(parent, heading);
        pin(anchor!(heading, topAnchor), anchor!(parent, topAnchor), 8.);
        pin(
            anchor!(heading, leadingAnchor),
            anchor!(parent, leadingAnchor),
            16.,
        );
        size(anchor!(heading, heightAnchor), 44.);
        if name == "Derniers épisodes" {
            let more = control(vc, "Tous les derniers épisodes", sel!(latest:));
            let _: () = msg_send![more,setTitle:ns("Tout voir"),forState:0usize];
            let _: () = msg_send![more,setTitleColor:color(p.accent),forState:0usize];
            let caption: Id = msg_send![more, titleLabel];
            let _: () = msg_send![caption,setFont:font("Lato-Bold",15.)];
            add(parent, more);
            size(anchor!(more, widthAnchor), 72.);
            size(anchor!(more, heightAnchor), 44.);
            pin(
                anchor!(more, trailingAnchor),
                anchor!(parent, trailingAnchor),
                -16.,
            );
            pin(
                anchor!(more, centerYAnchor),
                anchor!(heading, centerYAnchor),
                0.,
            );
            pin(
                anchor!(heading, trailingAnchor),
                anchor!(more, leadingAnchor),
                -4.,
            );
        }
        let bounds: Rect = msg_send![table, bounds];
        let width = (bounds.width / 2. - 7.).clamp(148., 212.).floor();
        let height = (width * 0.5625).ceil() + 46.;
        let flow = view(class!(UICollectionViewFlowLayout));
        let _: () = msg_send![flow,setScrollDirection:1isize];
        let _: () = msg_send![flow,setMinimumLineSpacing:12f64];
        let _: () = msg_send![flow,setItemSize:Size(width,height)];
        let _: () = msg_send![flow,setSectionInset:Insets(0.,16.,0.,16.)];
        let frame = Rect {
            x: 0.,
            y: 0.,
            width: bounds.width,
            height,
        };
        let alloc: Id = msg_send![class!(UICollectionView), alloc];
        let collection: Id = msg_send![alloc,initWithFrame:frame,collectionViewLayout:flow];
        let _: () = msg_send![collection,setTag:i as isize];
        let _: () = msg_send![collection,setBackgroundColor:color(p.background)];
        let _: () = msg_send![collection,setShowsHorizontalScrollIndicator:Bool::NO];
        let _: () = msg_send![collection,setContentInsetAdjustmentBehavior:2isize];
        let _: () = msg_send![collection,registerClass:class!(UICollectionViewCell),forCellWithReuseIdentifier:ns("card")];
        let _: () = msg_send![collection,setDataSource:vc];
        let _: () = msg_send![collection,setDelegate:vc];
        add(parent, collection);
        pin(
            anchor!(collection, topAnchor),
            anchor!(heading, bottomAnchor),
            6.,
        );
        pin(
            anchor!(collection, leadingAnchor),
            anchor!(parent, leadingAnchor),
            0.,
        );
        pin(
            anchor!(collection, trailingAnchor),
            anchor!(parent, trailingAnchor),
            0.,
        );
        pin(
            anchor!(collection, bottomAnchor),
            anchor!(parent, bottomAnchor),
            -4.,
        );
        size(anchor!(collection, heightAnchor), height);
        let _: () = msg_send![collection, release];
    }
}

pub(super) fn panel_row(table: Id, i: usize, name: &str, hint: &str, model: &Panel) -> Id {
    unsafe {
        if let Panel::Pair(cards) = model {
            let c = make_cell(table, "cataloguePair");
            let _: () = msg_send![c,setSelectionStyle:0isize];
            let _: () = msg_send![c,setBackgroundColor:color(palette().background)];
            let parent: Id = msg_send![c, contentView];
            pair(parent, i, cards);
            return c;
        }
        let alloc: Id = msg_send![class!(UITableViewCell), alloc];
        let c: Id = msg_send![alloc,initWithStyle:0isize,reuseIdentifier:null_mut::<AnyObject>()];
        let _: () = msg_send![c,setSelectionStyle:0isize];
        let _: () = msg_send![c,setBackgroundColor:color(palette().background)];
        let parent: Id = msg_send![c, contentView];
        match model {
            Panel::Featured(cards, index) => {
                if let Some(card) = cards.get(*index) {
                    banner(
                        parent,
                        i,
                        &card.name,
                        &card.hint,
                        card.image.as_ref(),
                        Some((*index, cards.len())),
                    );
                }
            }
            Panel::Banner(image) => banner(parent, i, name, hint, image.as_ref(), None),
            Panel::Shelf(_) => shelf(table, parent, i, name),
            Panel::Themes(choices) => themes(parent, choices),
            Panel::Pair(_) => unreachable!(),
        }
        msg_send![c, autorelease]
    }
}
pub(super) fn register(table: &mut ClassBuilder) {
    unsafe {
        let mut gradient = ClassBuilder::new(c"AnimeShade", class!(UIView)).unwrap();
        gradient.add_class_method(
            sel!(layerClass),
            layer_class as extern "C-unwind" fn(&'static AnyClass, Sel) -> &'static AnyClass,
        );
        gradient.register();
        table.add_method(sel!(chooseTheme:), choose_theme as Cmd);
        table.add_method(sel!(previousFeature:), previous as Cmd);
        table.add_method(sel!(nextFeature:), next as Cmd);
        table.add_method(sel!(openCard:), tap as Cmd);
        table.add_protocol(AnyProtocol::get(c"UICollectionViewDataSource").unwrap());
        table.add_protocol(AnyProtocol::get(c"UICollectionViewDelegate").unwrap());
        table.add_method(
            sel!(collectionView:numberOfItemsInSection:),
            count_items as extern "C-unwind" fn(Id, Sel, Id, isize) -> isize,
        );
        table.add_method(
            sel!(collectionView:cellForItemAtIndexPath:),
            item as extern "C-unwind" fn(Id, Sel, Id, Id) -> Id,
        );
        table.add_method(
            sel!(collectionView:didSelectItemAtIndexPath:),
            select_item as extern "C-unwind" fn(Id, Sel, Id, Id),
        );
    }
}
