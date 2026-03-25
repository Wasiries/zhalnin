use mpi::traits::*;
use mpi::topology::SimpleCommunicator;
use rand::Rng;
use std::cmp::Ordering;

/// Сортировка пузырьком на месте
fn bubble_sort(arr: &mut [u32]) {
    let n = arr.len();
    for i in 0..n {
        for j in 0..n - i - 1 {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
            }
        }
    }
}

/// Слияние двух отсортированных срезов в один новый вектор
fn merge(left: &[u32], right: &[u32]) -> Vec<u32> {
    let mut result = Vec::with_capacity(left.len() + right.len());
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            result.push(left[i]);
            i += 1;
        } else {
            result.push(right[j]);
            j += 1;
        }
    }
    result.extend_from_slice(&left[i..]);
    result.extend_from_slice(&right[j..]);
    result
}

fn main() {
    // Инициализация MPI
    let universe = mpi::initialize().unwrap();
    let world = universe.world();
    let rank = world.rank();
    let size = world.size();

    // Параметры задачи: размер глобального массива
    let n = 100; // должен быть кратен size
    let local_n = n / size as usize;

    if n % size as usize != 0 {
        if rank == 0 {
            eprintln!("Ошибка: размер массива {} должен быть кратен количеству процессов {}.", n, size);
        }
        return;
    }

    // Буфер для локальных данных
    let mut local_data = vec![0u32; local_n];

    // Шаг 1: рассылка данных от корня
    if rank == 0 {
        // Генерация случайного массива на корневом процессе
        let mut rng = rand::thread_rng();
        let mut global_data = (0..n).map(|_| rng.gen_range(0..100)).collect::<Vec<u32>>();
        println!("Исходный массив: {:?}", global_data);

        // Рассылка частей
        for i in 0..size as usize {
            let start = i * local_n;
            let end = start + local_n;
            let slice = &global_data[start..end];
            if i as i32 == rank {
                local_data.copy_from_slice(slice);
            } else {
                world.process_at_rank(i as i32).send(slice);
            }
        }
    } else {
        // Приём данных на остальных процессах
        let mut received = vec![0u32; local_n];
        world.process_at_rank(0).receive_into(&mut received[..]);
        local_data = received;
    }

    // Шаг 2: локальная сортировка пузырьком
    bubble_sort(&mut local_data);
    // println!("[{}] после локальной сортировки: {:?}", rank, local_data);

    // Шаг 3: транспозиционная сортировка (size фаз)
    for step in 0..size {
        let partner = if step % 2 == 0 {
            // чётная фаза: обмен между (0,1), (2,3), ...
            if rank % 2 == 0 {
                Some(rank + 1)
            } else {
                Some(rank - 1)
            }
        } else {
            // нечётная фаза: обмен между (1,2), (3,4), ...
            if rank % 2 == 1 {
                Some(rank + 1)
            } else {
                Some(rank - 1)
            }
        };

        let partner = partner.filter(|&p| p >= 0 && p < size);

        if let Some(partner_rank) = partner {
            // Отправляем свои данные соседу и получаем его данные
            let mut partner_data = vec![0u32; local_n];
            // Используем sendrecv для одновременной отправки и приёма (избегает дедлока)
            world.process_at_rank(partner_rank).sendrecv_into(
                &local_data[..],
                &mut partner_data[..],
            );

            // Сливаем два отсортированных массива
            let merged = merge(&local_data, &partner_data);
            // Разделяем результат: левая половина для процесса с меньшим рангом,
            // правая — для процесса с большим рангом.
            let (left_half, right_half) = merged.split_at(local_n);
            if rank < partner_rank {
                local_data.copy_from_slice(left_half);
            } else {
                local_data.copy_from_slice(right_half);
            }
        }
    }

    // Шаг 4: сбор результатов на корневом процессе
    let mut global_result = if rank == 0 {
        vec![0u32; n]
    } else {
        vec![]
    };

    world.process_at_rank(0).gather_into(&local_data[..], &mut global_result[..]);

    // Вывод отсортированного массива
    if rank == 0 {
        println!("Отсортированный массив: {:?}", global_result);
        // Проверка правильности сортировки
        let mut sorted = global_result.clone();
        sorted.sort();
        if global_result == sorted {
            println!("✅ Массив успешно отсортирован.");
        } else {
            println!("❌ Ошибка: массив не отсортирован.");
        }
    }
}