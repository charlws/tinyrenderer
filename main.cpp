#include "tgaimage.h"
#include <cmath>
#include <cstdlib>
#include <cstring>
#include <stdio.h>
#include <tuple>
#include <vector>

constexpr TGAColor white = {255, 255, 255, 255}; // attention, BGRA order
constexpr TGAColor green = {0, 255, 0, 255};
constexpr TGAColor red = {0, 0, 255, 255};
constexpr TGAColor blue = {255, 128, 64, 255};
constexpr TGAColor yellow = {0, 200, 255, 255};

void line(int ax, int ay, int bx, int by, TGAImage &framebuffer, TGAColor color) {
    bool transpose = std::abs(by - ay) > (bx - ax);
    if (transpose) {
        // ensure for-loop is on longer axis
        std::swap(ax, ay);
        std::swap(bx, by);
    }

    if (ax > bx) {
        // ensure left-to-right
        std::swap(ax, bx);
        std::swap(ay, by);
    }

    for (int tx = ax; tx <= bx; tx++) {
        float t = (tx - ax) / (float)(bx - ax);
        int ty = std::round(ay + (by - ay) * t);
        transpose ? framebuffer.set(ty, tx, color) : framebuffer.set(tx, ty, color);
    }
}

inline int scale_f2i(float t, int scale) {
    // t in [-1, 1]
    return std::round(t * (scale >> 1)) + (scale >> 1);
}

int main(int argc, char **argv) {
    constexpr int width = 2000;
    constexpr int height = 2000;
    TGAImage framebuffer(width, height, TGAImage::RGB);

    std::vector<std::tuple<float, float, float>> v;
    std::vector<std::tuple<int, int, int>> f;
    FILE *file = fopen("obj/diablo3_pose/diablo3_pose.obj", "r");
    char t[2];
    float x, y, z;
    int v1, v2, v3, vt;
    while (fscanf(file, "%s", t) == 1) {
        if (strcmp(t, "v") == 0) {
            fscanf(file, "%f %f %f", &x, &y, &z);
            v.push_back(std::make_tuple(x, y, z));
            // printf("read vec %f %f %f\n", x, y, z);
        } else if (strcmp(t, "f") == 0) {
            fscanf(file, "%d/%d/%d %d/%d/%d %d/%d/%d", &v1, &vt, &vt, &v2, &vt, &vt, &v3, &vt, &vt);
            f.push_back(std::make_tuple(v1, v2, v3));
            // printf("read face %d %d %d\n", v1, v2, v3);
        } else {
            fscanf(file, "%*c"); // skip line
        }
    }

    for (const auto &[v1, v2, v3] : f) {
        float v1x = std::get<0>(v[v1 - 1]), v1y = std::get<1>(v[v1 - 1]);
        float v2x = std::get<0>(v[v2 - 1]), v2y = std::get<1>(v[v2 - 1]);
        float v3x = std::get<0>(v[v3 - 1]), v3y = std::get<1>(v[v3 - 1]);
        int iv1x = scale_f2i(v1x, width), iv1y = scale_f2i(v1y, height);
        int iv2x = scale_f2i(v2x, width), iv2y = scale_f2i(v2y, height);
        int iv3x = scale_f2i(v3x, width), iv3y = scale_f2i(v3y, height);

        line(iv1x, iv1y, iv2x, iv2y, framebuffer, red);
        line(iv1x, iv1y, iv3x, iv3y, framebuffer, red);
        line(iv2x, iv2y, iv3x, iv3y, framebuffer, red);
    }

    framebuffer.write_tga_file("framebuffer.tga");
    return 0;
}
