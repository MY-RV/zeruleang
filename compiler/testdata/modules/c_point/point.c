#include "point.h"

Point moved(Point p, int dx) {
    p.x += dx;
    return p;
}

void move_x(Point *p, int dx) {
    p->x += dx;
}

Point *same(Point *p) {
    return p;
}
