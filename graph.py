import matplotlib.pyplot as plt
import pandas as pd
from matplotlib.animation import FuncAnimation

fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(12, 5))

state = {"last_dist_row": 0, "generation": 0, "last_calc_md5": None}

def setup_plots():
    ax1.set_title('Best individual value')
    ax1.grid(True, alpha=0.3)
    ax2.set_title('Best individual score across generations')
    ax2.grid(True, alpha=0.3)

def animate(_):
    # Plot 1: Latest Best Curve
    try:
        df_calc = pd.read_csv("result_curve.csv", names=['rX', 'rY'])
        
        if not df_calc.empty:
            ax1.clear()
            ax1.set_title('Best individual value')
            ax1.grid(True, alpha=0.3)
            
            # Re-draw static target
            try:
                df_target = pd.read_csv("target_curve.csv", names=['X', 'Y'])
                ax1.plot(df_target['X'], df_target['Y'], color='red', linestyle=':', alpha=0.7, label='Target')
            except Exception:
                pass
                
            # Draw current generation curve cleanly
            gen_color = plt.cm.jet((state["generation"] * 15) % 256)
            ax1.plot(df_calc['rX'], df_calc['rY'], color=gen_color, linestyle='-', alpha=0.9, label='Current')
    except Exception:
        pass

    # Plot 2: Fitness History (Appends naturally)
    try:
        df_dist = pd.read_csv('generation_iteration.csv', names=['iteration', 'fitness'])
        current_dist_len = len(df_dist)

        if current_dist_len > state["last_dist_row"]:
            ax2.clear()
            ax2.set_title('Best individual score across generations')
            ax2.grid(True, alpha=0.3)
            ax2.plot(df_dist['iteration'], df_dist['fitness'], marker="o", linestyle='-', color="blue", alpha=0.7)
            state["last_dist_row"] = current_dist_len
            state["generation"] = current_dist_len # Sync generation count to history length
    except Exception:
        pass

    return []

setup_plots()
ani = FuncAnimation(fig, animate, interval=333, cache_frame_data=False)
plt.show()
