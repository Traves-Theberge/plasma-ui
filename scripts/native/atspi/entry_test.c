// Local negative cases that cannot be constructed with normal editor input.
#include <assert.h>
#include <stdio.h>
#include "../../../linux/atspi/host.c"

uint64_t blood_ui_post_event(uint64_t host, uint64_t kind, uint64_t mods, int64_t a, int64_t b) {
    (void)host; (void)kind; (void)mods; (void)a; (void)b;
    abort();
}

uint64_t blood_ui_panel_origin(uint64_t host, float *xy, uint64_t len) {
    (void)host; (void)xy; (void)len;
    abort();
}
float blood_ui_ui_scale(uint64_t host) { (void)host; abort(); }

static void hierarchy(Tree *a) {
    UiA11yNode group = {.id=1, .role=UI_A11Y_ROLE_GROUP, .x=5, .y=7, .w=80, .h=80};
    UiA11yNode icon = {.id=2, .parent=1, .role=UI_A11Y_ROLE_IMAGE, .x=3, .y=4, .w=10, .h=10};
    UiA11yNode radio = {.id=3, .parent=1, .role=UI_A11Y_ROLE_RADIO_BUTTON};
    UiA11yNode embed = {.id=4, .role=UI_A11Y_ROLE_EMBED};
    UiA11yNode first[] = {group, icon, embed};
    set_viewport(a, 11, 17, 300, 200, 2, true);
    set_active(a, true);
    assert(update_tree(a, first, 3, NULL, 0, NULL, 0, 0, false));
    PlasmaNode *old = g_hash_table_lookup(a->nodes, &icon.id);
    assert(atk_object_get_role(ATK_OBJECT(old)) == ATK_ROLE_IMAGE);
    AtkRectangle r = rect(old, ATK_XY_SCREEN);
    assert(r.x == 27 && r.y == 39 && r.width == 20 && r.height == 20);
    assert(rect(old, ATK_XY_PARENT).x == 6 && rect(old, ATK_XY_WINDOW).x == 16);
    AtkObject *hit = child_at(ATK_COMPONENT(atk_object_get_parent(ATK_OBJECT(old))), 27, 39, ATK_XY_SCREEN);
    assert(hit == ATK_OBJECT(old));
    g_object_unref(hit);
    // Only an insertion and its surviving successor cross the ABI.
    UiA11yNode insert[] = {radio, icon};
    assert(update_tree(a, insert, 2, NULL, 0, NULL, 0, radio.id, true));
    PlasmaNode *key = g_object_ref(g_hash_table_lookup(a->nodes, &radio.id));
    assert(child_index(ATK_OBJECT(key)) == 0 && child_index(ATK_OBJECT(old)) == 1);
    assert(atk_object_get_role(ATK_OBJECT(key)) == ATK_ROLE_RADIO_BUTTON);
    assert(atk_state_set_contains_state(key->states, ATK_STATE_FOCUSED));
    assert(atk_object_get_role(a->frame->children->pdata[1]) == ATK_ROLE_EMBEDDED);
    UiA11yNode permutation[] = {group, icon, radio, embed};
    assert(update_tree(a, permutation, 4, NULL, 0, NULL, 0, 0, false));
    assert(child_index(ATK_OBJECT(key)) == 1 && child_index(ATK_OBJECT(old)) == 0);
    // A surviving control leaves its original parent without losing focus.
    radio.parent = 0;
    assert(update_tree(a, &radio, 1, NULL, 0, NULL, 0, 0, false));
    assert(atk_object_get_parent(ATK_OBJECT(key)) == ATK_OBJECT(a->frame));
    assert(child_index(ATK_OBJECT(key)) == 1);
    assert(atk_state_set_contains_state(key->states, ATK_STATE_FOCUSED));
    set_active(a, false);
    assert(!atk_state_set_contains_state(key->states, ATK_STATE_FOCUSED));
    set_active(a, true);
    assert(atk_state_set_contains_state(key->states, ATK_STATE_FOCUSED));
    uint64_t gone[] = {1, 2, 3, 4};
    assert(update_tree(a, NULL, 0, gone, 4, NULL, 0, 0, true));
    assert(!a->order->len && !g_hash_table_size(a->nodes) && !a->frame->children->len);
    assert(!action_count(ATK_ACTION(key)) && !grab_focus(ATK_COMPONENT(key)));
    assert(!atk_object_get_parent(ATK_OBJECT(key)) && rect(key, ATK_XY_SCREEN).width == 0);
    g_object_unref(key);
    puts("ATK geometry, roles, insertion, permutation, reparenting and retirement passed");
}

int main(void) {
    Tree app = {
        .frame = create_node(ATK_ROLE_FRAME, "Test"),
        .nodes = g_hash_table_new_full(g_int64_hash, g_int64_equal, NULL, g_object_unref),
        .order = g_ptr_array_new(),
        .host = 1
    };
    const uint8_t value[] = "é🚀Z";
    const uint64_t length = sizeof(value)-1;
    UiA11yNode field = {.id = 8, .role = UI_A11Y_ROLE_TEXT_FIELD, .value_len = length};
    assert(update_tree(&app, &field, 1, NULL, 0, value, length, field.id, true));
    PlasmaNode *old = g_object_ref(g_hash_table_lookup(app.nodes, &field.id));
    AtkText *text = ATK_TEXT(old);
    assert(atk_text_get_character_count(text) == 3);
    assert(!set_selection(&app, field.id+1, 0, 6));
    assert(set_selection(&app, field.id, 6, 2));
    gint a = 0, b = 0;
    char *selected = atk_text_get_selection(text, 0, &a, &b);
    assert(a == 1 && b == 2 && !strcmp(selected, "🚀"));
    g_free(selected);
    assert(atk_text_get_caret_offset(text) == 1);
    assert(!set_selection(&app, field.id, 1, 2));  // split é
    assert(atk_text_get_caret_offset(text) == -1 && !atk_text_get_n_selections(text));
    assert(!set_selection(&app, field.id, 2, 5));  // split rocket
    assert(!set_selection(&app, field.id, 2, UINT32_MAX));
    assert(set_selection(&app, field.id, 7, 7));
    assert(atk_text_get_caret_offset(text) == 3);
    field.role = UI_A11Y_ROLE_BUTTON;
    field.value_len = 0;
    assert(update_tree(&app, &field, 1, NULL, 0, NULL, 0, 0, false));
    assert(atk_state_set_contains_state(old->states, ATK_STATE_DEFUNCT));
    assert(!atk_text_get_character_count(text) && atk_text_get_caret_offset(text) == -1);
    assert(!set_selection(&app, field.id, 0, 0));
    PlasmaNode *button = g_hash_table_lookup(app.nodes, &field.id);
    assert(ATK_IS_ACTION(button) && !ATK_IS_TEXT(button));
    field.flags = UI_A11Y_FLAG_CHECKED;
    assert(update_tree(&app, &field, 1, NULL, 0, NULL, 0, field.id, true));
    assert(atk_object_get_role(ATK_OBJECT(button)) == ATK_ROLE_PUSH_BUTTON);
    assert(atk_state_set_contains_state(button->states, ATK_STATE_CHECKED));
    assert(!atk_state_set_contains_state(button->states, ATK_STATE_PRESSED));
    field.role = PLASMA_TOGGLE_ROLE;
    assert(update_tree(&app, &field, 1, NULL, 0, NULL, 0, field.id, true));
    assert(atk_object_get_role(ATK_OBJECT(button)) == ATK_ROLE_TOGGLE_BUTTON);
    assert(atk_state_set_contains_state(button->states, ATK_STATE_PRESSED));
    assert(!atk_state_set_contains_state(button->states, ATK_STATE_CHECKED));
    assert(action_count(ATK_ACTION(button)) == 1);
    field.flags = UI_A11Y_FLAG_DISABLED;
    assert(update_tree(&app, &field, 1, NULL, 0, NULL, 0, 0, true));
    assert(!atk_state_set_contains_state(button->states, ATK_STATE_PRESSED));
    assert(!action_count(ATK_ACTION(button)));
    assert(update_tree(&app, NULL, 0, &field.id, 1, NULL, 0, 0, true));
    assert(!app.order->len && !g_hash_table_size(app.nodes));
    g_object_unref(old);
    hierarchy(&app);
    g_ptr_array_unref(app.order);
    g_hash_table_unref(app.nodes);
    g_object_unref(app.frame);
    puts("ATK scalar boundaries, stale offsets and retained role checks passed");
}
