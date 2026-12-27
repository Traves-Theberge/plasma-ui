// Private single-line ATK reader. Only the field subtype advertises Text.
// Its copy always holds committed UTF-8, never the rendered placeholder.
typedef struct {
    PlasmaNode parent;
    gchar *value;
    gint length, anchor, caret;
} PlasmaEntry;
typedef PlasmaNodeClass PlasmaEntryClass;
static void entry_iface(AtkTextIface *iface);
G_DEFINE_TYPE_WITH_CODE(PlasmaEntry, plasma_entry, plasma_node_get_type(),
                        G_IMPLEMENT_INTERFACE(ATK_TYPE_TEXT, entry_iface))

static void entry_finalize(GObject *obj) {
    g_free(((PlasmaEntry *)obj)->value);
    G_OBJECT_CLASS(plasma_entry_parent_class)->finalize(obj);
}

static void plasma_entry_class_init(PlasmaEntryClass *cls) {
    G_OBJECT_CLASS(cls)->finalize = entry_finalize;
}

static void plasma_entry_init(PlasmaEntry *e) {
    e->value = g_strdup("");
    e->anchor = e->caret = -1;
}

static gint entry_length(AtkText *t) { return ((PlasmaEntry *)t)->length; }
static gint entry_caret(AtkText *t) { return ((PlasmaEntry *)t)->caret; }

static gchar *entry_text(AtkText *t, gint start, gint end) {
    PlasmaEntry *e = (PlasmaEntry *)t;
    if (end == -1 || end > e->length) end = e->length;
    if (start < 0 || start >= end) return g_strdup("");
    return g_utf8_substring(e->value, start, end);
}

static gunichar entry_char(AtkText *t, gint index) {
    PlasmaEntry *e = (PlasmaEntry *)t;
    if (index < 0 || index >= e->length) return 0;
    return g_utf8_get_char(g_utf8_offset_to_pointer(e->value, index));
}

static gint entry_ranges(AtkText *t) {
    PlasmaEntry *e = (PlasmaEntry *)t;
    return e->anchor != e->caret;
}

static gchar *entry_range(AtkText *t, gint index, gint *start, gint *end) {
    PlasmaEntry *e = (PlasmaEntry *)t;
    if (index || !entry_ranges(t)) {
        *start = *end = -1;
        return NULL;
    }
    *start = MIN(e->anchor, e->caret);
    *end = MAX(e->anchor, e->caret);
    return entry_text(t, *start, *end);
}

static void entry_iface(AtkTextIface *iface) {
    iface->get_text = entry_text;
    iface->get_character_at_offset = entry_char;
    iface->get_character_count = entry_length;
    iface->get_caret_offset = entry_caret;
    iface->get_n_selections = entry_ranges;
    iface->get_selection = entry_range;
}

static void entry_select(PlasmaEntry *e, gint anchor, gint caret) {
    const bool moved = e->caret != caret;
    const bool selection = (e->anchor != e->caret || anchor != caret) &&
        (MIN(e->anchor,e->caret) != MIN(anchor,caret) ||
         MAX(e->anchor,e->caret) != MAX(anchor,caret));
    e->caret = caret;
    e->anchor = anchor;
    if (selection) g_signal_emit_by_name(e, "text-selection-changed");
    if (moved && caret >= 0) g_signal_emit_by_name(e, "text-caret-moved", caret);
}

// Text offsets on AT-SPI count Unicode scalar values, not UTF-8 bytes,
// UTF-16 units or the editor's grapheme stops. Never round a broken offset.
static gint byte_offset(const gchar *value, gsize len, uint32_t at) {
    if (at > len || ((guchar)value[at] & 0xc0) == 0x80) return -1;
    return (gint)g_utf8_pointer_to_offset(value, value+at);
}

// Take ownership of the validated value. Isolate one replacement by stripping
// the longest common prefix and suffix at scalar boundaries.
static void entry_update(PlasmaEntry *e, gchar *next, bool notify) {
    gchar *before = e->value;
    if (!strcmp(before, next)) { g_free(next); return; }
    const gint count = (gint)g_utf8_strlen(next, -1);
    const gchar *a = before, *b = next;
    gint prefix = 0, suffix = 0;
    while (*a && *b && g_utf8_get_char(a) == g_utf8_get_char(b)) {
        a = g_utf8_next_char(a);
        b = g_utf8_next_char(b);
        ++prefix;
    }
    const gchar *old_end = before+strlen(before), *new_end = next+strlen(next);
    while (old_end > a && new_end > b) {
        const gchar *x = g_utf8_prev_char(old_end), *y = g_utf8_prev_char(new_end);
        if (g_utf8_get_char(x) != g_utf8_get_char(y)) break;
        old_end = x;
        new_end = y;
        ++suffix;
    }
    if (notify && old_end > a) {
        gchar *part = g_strndup(a, old_end-a);
        g_signal_emit_by_name(e, "text-remove", prefix, e->length-prefix-suffix, part);
        g_free(part);
    }
    e->value = next;
    e->length = count;
    g_free(before);
    if (notify && new_end > b) {
        gchar *part = g_strndup(b, new_end-b);
        g_signal_emit_by_name(e, "text-insert", prefix, count-prefix-suffix, part);
        g_free(part);
    }
}
