typedef struct point {
    int x;
    int y;
} Point;

Point moved(Point p, int dx);
void move_x(Point *p, int dx);
Point *same(Point *p);
