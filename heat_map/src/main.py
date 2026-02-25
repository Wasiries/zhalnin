import pandas as pd
#import matplotlib
#matplotlib.use("Qt5Agg")
import matplotlib.pyplot as plt
import numpy as np

# Загрузка данных
df = pd.read_csv('/home/wasiries/Programming/zhalnin/heat_map/src/map.csv', header=None)
data = df.values

# Создание графика
plt.figure(figsize=(12,8))

# Тепловая карта
plt.imshow(data, cmap='hot', aspect='auto', vmin=0, vmax=1)
plt.colorbar(label='Температура')
plt.title('Температурная карта пластинки')
plt.xlabel('X координата')
plt.ylabel('Y координата')

plt.show()

# Статистика
print(f"Размер сетки: {data.shape}")
print(f"Средняя температура: {np.mean(data):.3f}")
print(f"Минимальная: {np.min(data):.3f}")
print(f"Максимальная: {np.max(data):.3f}")
