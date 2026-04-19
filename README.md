# Wordle-RS

一個用 Rust 實現的 Wordle 自動猜測器，使用信息理論（香農熵）來優化猜測策略。

## 專案概述

Wordle-RS 是一個高效的 Wordle 遊戲自動解題器。它模擬 Wordle 遊戲的猜測過程，通過計算每個可能猜測詞的信息熵來選擇最佳的猜測詞，從而最小化平均猜測次數。

專案包含以下主要組件：
- **Guesser**: 負責選擇最佳猜測詞的邏輯
- **Player**: 模擬 Wordle 遊戲的答案生成和回應
- **Statistics**: 運行大量模擬並生成統計報告

## 功能特點

- 🚀 **高效算法**: 使用並行計算和熵最大化策略
- 📊 **統計分析**: 自動運行模擬並生成猜測次數分布圖表
- 🎯 **優化猜測**: 基於詞頻和信息理論的智能猜測選擇
- 🔧 **可配置**: 支持自定義參數和數據集

## 安裝

### 系統需求

- Rust 1.70+ (支援 2024 edition)
- Cargo 套件管理器

### 編譯

```bash
git clone https://github.com/yourusername/wordle-rs.git
cd wordle-rs
cargo build --release
```

## 使用方法

### 運行模擬

```bash
cargo run --release
```

這將運行 1000 場遊戲模擬，並輸出統計結果：

```
=== Wordke ===
正在執行 1000 次自動對戰模擬...
總遊戲數：1000 場
平均猜測次數：4.23 次
最少猜測：3 次
最多猜測：8 次

=== 猜測次數分布圖表（ASCII Bar Chart）===
平均猜測次數：4.23 次 | 最少：3 次 | 最多：8 次

 3 次猜測：  15 場  15.00% | ███
 4 次猜測：  45 場  45.00% | ███████████████
 ...
```

### 自定義模擬次數

修改 `src/main.rs` 中的 `stat::run_simulations(1000)` 來改變模擬場數。

## 數據集

專案使用以下數據文件：

- `datasets/answers.txt`: 可能的答案詞列表（2315 個詞）
- `datasets/possible.txt`: 所有合法猜測詞列表（約 10000 個詞）
- `datasets/freq_map.json`: 詞頻統計數據

## 專案結構

```
wordle-rs/
├── Cargo.toml
├── src/
│   ├── main.rs          # 主程式入口
│   ├── stat.rs          # 統計和模擬邏輯
│   └── game/
│       ├── mod.rs       # 遊戲模塊導出
│       ├── guesser.rs   # 猜測器實現
│       ├── player.rs    # 玩家模擬
│       └── tools.rs     # 工具函數和評估邏輯
└── datasets/
    ├── answers.txt
    ├── possible.txt
    └── freq_map.json
```

## 依賴

- `rand`: 隨機數生成
- `indicatif`: 進度條顯示
- `rayon`: 並行計算
- `anyhow`: 錯誤處理
- `serde` & `serde_json`: JSON 序列化

## 貢獻

歡迎提交 Issue 和 Pull Request！

## 授權

MIT License</content>
<parameter name="filePath">/home/hardway/my_projects/wordle-rs/README.md