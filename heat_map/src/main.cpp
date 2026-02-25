#include <iostream>
#include <fstream>
#include "cnpy.h"
#include <ctime>
#include <omp.h>

void save_csv(double** map, int cols, int rows) {
    std::ofstream file("/home/wasiries/Programming/zhalnin/heat_map/src/map.csv");

    for (int i = 0; i < rows; i++)
    {
        for (int j = 0; j < cols; j++) {
            file << map[i][j];
            if (j < cols - 1) {
                file << ",";
            }
        }
        file << "\n";
    }

    file.close();
}

double** make_map(double lx, double ly, int nx, int ny, int iter) {
    double hx = lx / double(nx);
    double hy = ly / double(ny);
    double** map = new double*[ny + 1];
    for (int i = 0; i <= ny; i++) {
        map[i] = new double[nx + 1];
        map[i][0] = 1.0;
        for (int j = 1; j <= nx; j++) {
            map[i][j] = 0.0;
        }
    }
    double start = omp_get_wtime();
    #pragma omp parallel for schedule(static)
        for (int k = 0; k < iter; k++) {
        //#pragma omp parallel for
            for (int i = 1; i < ny; i++) {
        //#pragma omp parallel for
                for (int j = 1; j < nx; j++) {
                    // TODO: rewrite and use proper heat distribution formula
                    map[i][j] = (map[i][j - 1] + map[i][j + 1] + map[i - 1][j] + map[i + 1][j]) * 0.25;
                }
            }
        }
    std::cout << "omp time: " << (omp_get_wtime() - start) << " ms\n";
    return map;
}

int main() {
    int cols = 1000, rows = 1000;
    int tn = 32;
    omp_set_num_threads(tn);
    int begin = clock();
    double** map = make_map(10.0, 10.0, cols, rows, 1000);
    int end = clock();
    std::cout << "total time: " << double(end - begin) / CLOCKS_PER_SEC << " ms (" << tn << " threads)\n";
    save_csv(map, cols + 1, rows + 1);
}