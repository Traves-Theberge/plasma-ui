// Exactly one application is open in this isolated, window-manager-free X server.
#include <X11/Xlib.h>
#include <X11/extensions/XTest.h>
#include <stdlib.h>
#include <string.h>
int main(int argc, char **argv) {
    if (!getenv("PLASMA_PRIVATE_XVFB") || (argc < 2 || argc > 4)) return 1;
    Display *d = XOpenDisplay(NULL);
    if (!d) return 2;
    Window root = DefaultRootWindow(d), parent, *wins, win = None;
    unsigned n;
    if (!XQueryTree(d,root,&root,&parent,&wins,&n)) return 3;
    for (unsigned i=0;i<n;i++) {
        char *title = NULL;
        if (XFetchName(d,wins[i],&title) && title && strstr(title,argv[1])) win=wins[i];
        if (title) XFree(title);
    }
    XFree(wins);
    if (!win) return 4;
    if (argc == 4) {
        XSetInputFocus(d,win,RevertToParent,CurrentTime);
        XTestFakeMotionEvent(d,-1,atoi(argv[2]),atoi(argv[3]),0);
        XTestFakeButtonEvent(d,1,True,30);
        XTestFakeButtonEvent(d,1,False,30);
        XTestFakeMotionEvent(d,-1,1,1,30);
    } else if (argc == 3) {
        const char *name = argv[2];
        const char *modifier = NULL;
        if (!strncmp(name,"Shift+",6)) { name += 6; modifier = "Shift_L"; }
        else if (!strncmp(name,"Ctrl+",5)) { name += 5; modifier = "Control_L"; }
        else if (!strncmp(name,"Alt+",4)) { name += 4; modifier = "Alt_L"; }
        KeyCode key = XKeysymToKeycode(d,XStringToKeysym(name));
        KeyCode mod = modifier ? XKeysymToKeycode(d,XStringToKeysym(modifier)) : 0;
        if (!key || (modifier && !mod)) return 5;
        XSetInputFocus(d,win,RevertToParent,CurrentTime);
        if (mod) XTestFakeKeyEvent(d,mod,True,10);
        XTestFakeKeyEvent(d,key,True,10);
        XTestFakeKeyEvent(d,key,False,10);
        if (mod) XTestFakeKeyEvent(d,mod,False,10);
    } else {
        XEvent e = {0};
        e.xclient.type = ClientMessage;
        e.xclient.window = win;
        e.xclient.message_type = XInternAtom(d,"WM_PROTOCOLS",False);
        e.xclient.format = 32;
        e.xclient.data.l[0] = XInternAtom(d,"WM_DELETE_WINDOW",False);
        XSendEvent(d,win,False,NoEventMask,&e);
    }
    XSync(d,False);
    XCloseDisplay(d);
}
