// Both arrangements use the same visible rows as the classic menu, so the
// image worker and the selection always refer to the same page.
#pragma once
static void wide_header(const App *a) {
    fill(0, 0, 1280, 720, PAPER);
    fill(0, 0, 1280, 82, WHITE);
    badge(34, 20, 42);
    text(90, 23, 210, 26, TEXT, "Anime-Sama", false);
    for (int i = 0; i < 5; i++) {
        int x = 299 + i * 159;
        bool focus = i == (a->sidebar ? a->nav : a->tab);
        if (focus && a->sidebar) box(x, 17, 150, 48, PURPLE);
        else if (focus) fill(x + 24, 77, 102, 5, PRIMARY);
        text(x, 27, 150, 21, focus ? (a->sidebar ? INK : PRIMARY) : MUTED, tabs[i], true);
    }
    text(1112, 28, 158, 19, PRIMARY, TV_SEARCH "  Recherche", false);
    text(35, 668, 1210, 20, MUTED, TV_HELP, true);
}

static void rail(const App *a, bool home_page, int y) {
    int count = home_page ? 4 : ROWS;
    int step = 1220 / count, w = step - 16, h = w * 9 / 16;
    for (int i = 0; i < count; i++) {
        int n = visible(a, i + (home_page ? 1 : 0));
        if (n < 0) break;
        const Row *r = a->page->rows + n;
        int x = 38 + i * step;
        bool active = n == a->page->selected && !a->sidebar;
        int z = active ? (int)(w*.03f*a->lift) : 0;
        image(x-z,y-z/2,w+2*z,h+z,r->image);
        if (active) {
            float col = a->focus - (home_page ? 1.f : 0.f);
            if (col < 0.f) col = 0.f;
            if (col > count-1) col = (float)(count-1);
            fill(38 + (int)(col*step),y-9,w,5,PRIMARY);
        }
        text(x, y + h + 9, w, 20, active ? PRIMARY : TEXT, r->title, false);
    }
}

static void wide_menu(const App *a) {
    const Page *p = a->page;
    bool home_page = p->featured > 0;
    int focus = home_page ? a->hero : p->selected;
    const Row *r = p->rows + focus;
    char label[80];
    snprintf(label, sizeof label, "%s     %02d   /   %02d",
             home_page ? "À L'AFFICHE" : "CATALOGUE", focus + 1,
             home_page ? p->featured : p->count);
    wide_header(a);
    if (a->layout == CINEMA) {
        int h = home_page ? 302 : 344;
        fill(0, 82, 1280, h, PURPLE);
        int w = h * 16 / 9;
        image(1280 - w, 82, w, h, r->image);
        int x0 = ui_px(1280 - w), edge = ui_px(160);
        for (int j = ui_px(82); j < ui_px(82 + h); j++) {
            uint32_t *line = pixels + j * surface->pitch + x0;
            for (int i = 0; i < edge; i++)
                line[i] = blend(line[i], PURPLE, (edge - i) * 256 / edge);
        }
        text(46, 118, 570, 20, LIME, label, false);
        display_font = true;
        int size = 58;
        while (size > 32 && measure(r->title, size) > 592) size -= 2;
        text(44, 161, 600, size, INK, r->title, false);
        display_font = false;
        text(46, 239, 575, 22, SOFT, r->detail, false);
        if (!home_page || p->selected < p->featured) {
            box(46, 296, 222, 52, LIME);
            text(46, 307, 222, 22, 0x121321ff, TV_ACCEPT "  Ouvrir", true);
        }
        text(38, 94 + h, 920, 24, TEXT, home_page ? "Derniers épisodes" : p->source.title, false);
        rail(a, home_page, 130 + h);
    } else {
        int selected = p->selected;
        const Row *item = p->rows + selected;
        int count = home_page ? 4 : ROWS;
        if (home_page && selected < p->featured && !a->sidebar)
            box(32, 111, 710, 404, PRIMARY);
        int pan = (int)(a->slide*16.f + 2.f*a->focus);
        image(37+pan, 116, 700, 394, item->image);
#ifdef PS4
        // A narrow moving highlight only during selection. Bound work to the strip.
        if (a->lift > 0.f && a->lift < 1.f && cover(item->image)) {
            int left = ui_px(37+pan), right=left+ui_px(700);
            for (int j=0;j<ui_px(394);j++) {
                int x = left+(int)(a->lift*ui_px(930))-j/3-74;
                uint32_t *line = pixels+(ui_px(116)+j)*surface->pitch;
                for (int k=-64;k<=64;k++) if (x+k>=left && x+k<right)
                    line[x+k]=blend(line[x+k],INK,(64-(k<0?-k:k))/2);
            }
        }
#endif
        text(38, 527, 693, 32, TEXT, item->title, false);
        text(38, 577, 692, 21, MUTED, item->detail, false);
        text(772, 113, 465, 23, PRIMARY, home_page ? "Derniers épisodes" : label, false);
        for (int i = 0; i < count; i++) {
            int n = visible(a, i + (home_page ? 1 : 0));
            if (n < 0) break;
            int y = 160 + i * (home_page ? 120 : 96);
            const Row *entry = p->rows + n;
            bool active = n == selected && !a->sidebar;
            box(767, y, 476, 87, active ? PURPLE : WHITE);
            int zoom = active ? (int)(4.f*a->lift+.5f) : 0;
            image(775-zoom,y+7-zoom/2,130+zoom*2,73+zoom,entry->image);
            if (active) {
                float slot = a->focus-(home_page ? 1.f : 0.f);
                if (slot < 0.f) slot=0.f;
                if (slot > count-1) slot=(float)(count-1);
                int top=160+(int)(slot*(home_page?120:96));
                fill(757,top+5,5,77,PRIMARY);
                fill(762,top,10,5,PRIMARY);
                fill(762,top+82,10,5,PRIMARY);
            }
            text(921, y + 16, 308, 20, active ? INK : TEXT, entry->title, false);
            text(921, y + 48, 306, 17, active ? LIME : MUTED, entry->detail, false);
        }
    }
}
