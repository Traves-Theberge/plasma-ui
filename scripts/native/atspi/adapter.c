// Private single-window experiment for Blood 0.0.24. This file replaces
// a11y_linux.c only in the diagnostic build. All data comes from Blood's ABI.
#include "ui_linux.h"
#include <atk/atk.h>
#include <atk-bridge.h>
UI_LINUX_DEP_LIB("atk-bridge-2.0");
UI_LINUX_DEP_LIB("atk-1.0");
UI_LINUX_DEP_LIB("gobject-2.0");
UI_LINUX_DEP_LIB("glib-2.0");

typedef struct {
    AtkObject parent;
    GPtrArray *children;  // borrowed, the node table owns each entry
    AtkStateSet *states;
    uint64_t id, parent_id, host;
} PlasmaNode;
typedef AtkObjectClass PlasmaNodeClass;
G_DEFINE_TYPE(PlasmaNode, plasma_node, ATK_TYPE_OBJECT)

// Only actionable nodes expose the Action interface. The callback queues a
// real Blood input. It never calls the gallery update function directly.
typedef struct { PlasmaNode parent; } PlasmaAction;
typedef PlasmaNodeClass PlasmaActionClass;
static void action_iface(AtkActionIface *iface);
G_DEFINE_TYPE_WITH_CODE(PlasmaAction, plasma_action, plasma_node_get_type(),
                        G_IMPLEMENT_INTERFACE(ATK_TYPE_ACTION, action_iface))
static void plasma_action_init(PlasmaAction *node) { (void)node; }
static void plasma_action_class_init(PlasmaActionClass *cls) { (void)cls; }

static bool pressable(AtkRole role) {
    return role == ATK_ROLE_PUSH_BUTTON || role == ATK_ROLE_CHECK_BOX;
}

static gint action_count(AtkAction *action) {
    PlasmaNode *n = (PlasmaNode *)action;
    return n->host && n->id && pressable(atk_object_get_role(ATK_OBJECT(n))) &&
        atk_state_set_contains_state(n->states, ATK_STATE_ENABLED) &&
        !atk_state_set_contains_state(n->states, ATK_STATE_DEFUNCT);
}

static const gchar *action_name(AtkAction *action, gint i) {
    return i == 0 && action_count(action) ? "click" : NULL;
}

static gboolean activate(AtkAction *action, gint i) {
    if (i != 0 || !action_count(action)) return FALSE;
    PlasmaNode *n = (PlasmaNode *)action;
    return blood_linux_post_event(n->host, UI_EV_A11Y_ACTION, UI_A11Y_ACT_PRESS,
        (int32_t)(uint32_t)n->id, (int32_t)(n->id >> 32)) == 1;
}

static void action_iface(AtkActionIface *iface) {
    iface->get_n_actions = action_count;
    iface->get_name = action_name;
    iface->get_localized_name = action_name;
    iface->do_action = activate;
}

static gint child_count(AtkObject *obj) {
    return (gint)((PlasmaNode *)obj)->children->len;
}

static AtkObject *child_ref(AtkObject *obj, gint index) {
    GPtrArray *items = ((PlasmaNode *)obj)->children;
    return index >= 0 && (guint)index < items->len ? g_object_ref(items->pdata[index]) : NULL;
}

static gint child_index(AtkObject *obj) {
    PlasmaNode *parent = (PlasmaNode *)atk_object_get_parent(obj);
    guint i;
    return parent && g_ptr_array_find(parent->children, obj, &i) ? (gint)i : -1;
}

static AtkStateSet *state_ref(AtkObject *obj) {
    return g_object_ref(((PlasmaNode *)obj)->states);
}

static void dispose_node(GObject *obj) {
    PlasmaNode *node = (PlasmaNode *)obj;
    g_ptr_array_unref(node->children);
    g_object_unref(node->states);
    G_OBJECT_CLASS(plasma_node_parent_class)->finalize(obj);
}

static void plasma_node_class_init(PlasmaNodeClass *cls) {
    cls->get_n_children = child_count;
    cls->ref_child = child_ref;
    cls->get_index_in_parent = child_index;
    cls->ref_state_set = state_ref;
    G_OBJECT_CLASS(cls)->finalize = dispose_node;
}

static void plasma_node_init(PlasmaNode *node) {
    node->children = g_ptr_array_new();
    node->states = atk_state_set_new();
    atk_state_set_add_state(node->states, ATK_STATE_VISIBLE);
    atk_state_set_add_state(node->states, ATK_STATE_SHOWING);
}

struct UiLinuxA11y {
    GHashTable *nodes;
    GPtrArray *order;  // preserve first appearance in the Blood stream
    PlasmaNode *frame;
    uint64_t focus, host;
};

void plasma_test_bind_host(UiLinuxA11y *a, uint64_t host) { a->host = host; }

static PlasmaNode *root;
static AtkObject *app_root(void) { return ATK_OBJECT(root); }
static const gchar *toolkit_name(void) { return "Plasma (private test)"; }
static const gchar *toolkit_version(void) { return "0.2.0"; }

static PlasmaNode *create_node(AtkRole role, const char *name) {
    PlasmaNode *node = g_object_new(pressable(role) ? plasma_action_get_type() : plasma_node_get_type(), NULL);
    atk_object_initialize(ATK_OBJECT(node), NULL);
    atk_object_set_role(ATK_OBJECT(node), role);
    atk_object_set_name(ATK_OBJECT(node), name);
    return node;
}

static void attach(PlasmaNode *node, PlasmaNode *parent) {
    AtkObject *obj = ATK_OBJECT(node);
    AtkObject *prev = atk_object_get_parent(obj);
    if (prev == (AtkObject *)parent) return;
    if (prev) {
        int i = child_index(obj);
        g_ptr_array_remove_index(((PlasmaNode *)prev)->children, i);
        g_signal_emit_by_name(prev, "children-changed::remove", i, obj);
    }
    atk_object_set_parent(obj, (AtkObject *)parent);
    if (parent) {
        g_ptr_array_add(parent->children, node);
        g_signal_emit_by_name(parent, "children-changed::add", parent->children->len-1, obj);
    }
}

static void state(PlasmaNode *node, AtkStateType key, bool active) {
    gboolean changed = active ? atk_state_set_add_state(node->states, key)
                              : atk_state_set_remove_state(node->states, key);
    if (changed) atk_object_notify_state_change(ATK_OBJECT(node), key, active);
}

static AtkRole role(uint8_t kind) {
    switch (kind) {
        case UI_A11Y_ROLE_GRID: return ATK_ROLE_TABLE;
        case UI_A11Y_ROLE_SCROLL_VIEW: return ATK_ROLE_SCROLL_PANE;
        case UI_A11Y_ROLE_LIST: return ATK_ROLE_LIST;
        case UI_A11Y_ROLE_LIST_ITEM: return ATK_ROLE_LIST_ITEM;
        case UI_A11Y_ROLE_HEADING: return ATK_ROLE_HEADING;
        case UI_A11Y_ROLE_LABEL: return ATK_ROLE_LABEL;
        case UI_A11Y_ROLE_BUTTON: return ATK_ROLE_PUSH_BUTTON;
        case UI_A11Y_ROLE_TEXT_FIELD: return ATK_ROLE_ENTRY;
        case UI_A11Y_ROLE_SWITCH: return ATK_ROLE_CHECK_BOX;
        case UI_A11Y_ROLE_DIALOG: return ATK_ROLE_DIALOG;
        default: return ATK_ROLE_PANEL;
    }
}

static char *slice(const uint8_t *text, uint64_t len, uint32_t at, uint32_t size) {
    if (!text || at > len || size > len-at) return g_strdup("");
    return g_utf8_make_valid((const char *)text+at, size);
}

UiLinuxA11y *ui_linux_a11y_create(const char *title) {
    if (root || !g_getenv("PLASMA_PRIVATE_ATSPI")) return NULL;
    AtkUtilClass *util = g_type_class_ref(ATK_TYPE_UTIL);
    util->get_root = app_root;
    util->get_toolkit_name = toolkit_name;
    util->get_toolkit_version = toolkit_version;
    root = create_node(ATK_ROLE_APPLICATION, title);
    UiLinuxA11y *a = g_new0(UiLinuxA11y, 1);
    a->frame = create_node(ATK_ROLE_FRAME, title);
    attach(a->frame, root);
    a->order = g_ptr_array_new();
    a->nodes = g_hash_table_new_full(g_int64_hash, g_int64_equal, NULL, g_object_unref);
    if (atk_bridge_adaptor_init(NULL, NULL) != 0) g_error("Private AT-SPI bridge init failed");
    state(a->frame, ATK_STATE_ACTIVE, true);
    return a;
}

bool ui_linux_a11y_update(UiLinuxA11y *a, const UiA11yNode *nodes, uint64_t count,
    const uint64_t *removed, uint64_t nremoved, const uint8_t *text, uint64_t len,
    uint64_t focus, bool focus_changed) {
    if (!a || (count && !nodes) || (nremoved && !removed)) return false;
    if (focus_changed) a->focus = focus;
    for (uint64_t i=0; i<nremoved; ++i) {
        PlasmaNode *node = g_hash_table_lookup(a->nodes, removed+i);
        if (!node) continue;
        node->host = 0;
        attach(node, NULL);
        state(node, ATK_STATE_DEFUNCT, true);
        g_ptr_array_remove(a->order, node);
        g_hash_table_remove(a->nodes, removed+i);
    }
    for (uint64_t i=0; i<count; ++i) {
        const UiA11yNode *n = &nodes[i];
        if (!n->id) continue;
        PlasmaNode *node = g_hash_table_lookup(a->nodes, &n->id);
        if (!node) {
            node = create_node(role(n->role), "");
            node->id = n->id;
            g_hash_table_insert(a->nodes, &node->id, node);
            g_ptr_array_add(a->order, node);
        }
        node->parent_id = n->parent;
        node->host = a->host;
        AtkObject *obj = ATK_OBJECT(node);
        if (atk_object_get_role(obj) != role(n->role)) atk_object_set_role(obj, role(n->role));
        char *label = slice(text, len, n->label_at, n->label_len);
        char *value = slice(text, len, n->value_at, n->value_len);
        if (g_strcmp0(atk_object_get_name(obj), label)) atk_object_set_name(obj, label);
        if (g_strcmp0(atk_object_get_description(obj), value)) atk_object_set_description(obj, value);
        // Match Blood's own indeterminate convention on the wire.
        state(node, ATK_STATE_INDETERMINATE, n->role == UI_A11Y_ROLE_SWITCH &&
            !(n->flags & UI_A11Y_FLAG_CHECKED) && !strcmp(value, "mixed"));
        g_free(label);
        g_free(value);
        bool enabled = !(n->flags & UI_A11Y_FLAG_DISABLED);
        state(node, ATK_STATE_ENABLED, enabled);
        state(node, ATK_STATE_SENSITIVE, enabled);
        state(node, ATK_STATE_FOCUSABLE, enabled && (n->role == UI_A11Y_ROLE_BUTTON ||
            n->role == UI_A11Y_ROLE_TEXT_FIELD || n->role == UI_A11Y_ROLE_SWITCH));
        state(node, ATK_STATE_CHECKED, n->flags & UI_A11Y_FLAG_CHECKED);
        state(node, ATK_STATE_EXPANDED, n->flags & UI_A11Y_FLAG_EXPANDED);
        state(node, ATK_STATE_SELECTABLE, n->flags & UI_A11Y_FLAG_SELECTABLE);
        state(node, ATK_STATE_SELECTED, n->flags & UI_A11Y_FLAG_SELECTED);
        state(node, ATK_STATE_READ_ONLY, n->flags & UI_A11Y_FLAG_READ_ONLY);
    }
    // Attach after all additions. Blood can deliver children before parents.
    for (guint i=0; i<a->order->len; ++i) {
        PlasmaNode *node = a->order->pdata[i];
        PlasmaNode *parent = g_hash_table_lookup(a->nodes, &node->parent_id);
        attach(node, parent && parent != node ? parent : a->frame);
        state(node, ATK_STATE_FOCUSED, node->id == a->focus);
    }
    return true;
}

bool ui_linux_a11y_announce(UiLinuxA11y *a, const uint8_t *text, uint64_t len, bool polite) {
    if (!a || !text || !len || len > G_MAXSSIZE ||
        !g_utf8_validate((const char *)text, (gssize)len, NULL)) return false;
    char *message = g_strndup((const char *)text, len);
    // ATK 2.50+ maps notification to the accessibility bus with a priority.
    g_signal_emit_by_name(a->frame, "notification", message,
        polite ? ATK_LIVE_POLITE : ATK_LIVE_ASSERTIVE);
    g_free(message);
    return true;
}

void ui_linux_a11y_destroy(UiLinuxA11y *a) {
    if (!a) return;
    for (guint i=0; i<a->order->len; ++i)
        ((PlasmaNode *)a->order->pdata[i])->host = 0;
    atk_bridge_adaptor_cleanup();
    g_ptr_array_unref(a->order);
    g_hash_table_unref(a->nodes);
    g_object_unref(a->frame);
    g_clear_object(&root);
    g_free(a);
}
