//! === src/stat.rs ===
//!
//! 統計和可視化模塊
//!
//! 該模塊負責：
//! 1. 運行多個遊戲實例的模擬（auto-play）
//! 2. 收集猜測次數的統計數據
//! 3. 生成ASCII圖表進行可視化
//!
//! 主要用途是評估Guesser策略的平均效能和分布特徵。
use crate::game::DigitEvaluationResult;
use crate::game::Guesser;
use crate::game::Player;
use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use std::collections::HashMap;
use std::fs;
use std::{
    fs::File,
    io::{BufRead, BufReader},
};

/// 模擬統計結果
///
/// 包含所有遊戲的統計信息，用於分析Guesser策略的效能。
pub struct SimulationStats {
    /// 遊戲總數
    pub num_games: usize,
    /// 平均猜測次數（所有遊戲）
    pub avg_guesses: f64,
    /// 最少猜測次數（最優情況）
    pub min_guesses: usize,
    /// 最多猜測次數（最差情況）
    pub max_guesses: usize,
    /// 直方圖：猜測次數 -> 該次數出現的遊戲場數
    pub hist: HashMap<usize, usize>,
}
/// 使用 Sigmoid 對 word frequency 做 weighting + normalize
///
/// steepness: 控制轉變陡峭程度（越大越接近 step function）
///   - 推薦從 5.0 ~ 15.0 開始測試
///   - 10.0 是很多 solver 常用的中間值
/// midpoint: sigmoid 的中心點，通常設成 raw frequency 的中位數或固定值（如 1e-6 ~ 1e-5）
pub fn create_freq_map_sigmoid(
    answers: &[String],
    steepness: f64, // 建議預設 10.0
    midpoint: f64,  // 建議從 raw_map 的中位數或 1e-6 開始
) -> HashMap<String, f64> {
    let content = fs::read_to_string("freq_map.json").expect("無法讀取 freq_map.json");

    let raw_map: HashMap<String, f64> = serde_json::from_str(&content).expect("JSON 格式錯誤");

    let mut freq_map = HashMap::with_capacity(answers.len());
    let mut total = 0.0;

    for word in answers {
        let raw_freq = raw_map.get(word).copied().unwrap_or(1e-10);

        // Sigmoid 轉換：把 raw_freq 壓縮到 (0,1) 區間
        // 公式： 1 / (1 + exp(-steepness * (raw_freq - midpoint)))
        let weight = 1.0 / (1.0 + (-steepness * (raw_freq - midpoint)).exp());

        freq_map.insert(word.clone(), weight);
        total += weight;
    }

    // 正規化成機率分佈
    if total > 0.0 {
        for v in freq_map.values_mut() {
            *v /= total;
        }
    } else {
        let uniform = 1.0 / answers.len() as f64;
        for v in freq_map.values_mut() {
            *v = uniform;
        }
    }

    freq_map
}
/// 運行指定數量的遊戲模擬，收集統計數據
///
/// 每場遊戲的流程：
/// 1. 創建一個隨機秘密數字的Player
/// 2. 初始化Guesser（包含10000個候選項）
/// 3. 循環：Guesser提出猜測 -> Player給出A/B反饋 -> 更新候選範圍
/// 4. 直到Guesser猜中（A=4）為止，記錄猜測次數
///
/// # 參數
/// - `num_games`: 要模擬的遊戲場數
///
/// # 返回值
/// 包含所有統計數據的SimulationStats結構體
///
/// # 恐慌
/// 如果Guesser無法從候選範圍中猜測出正確答案（這表示邏輯錯誤）
pub fn run_simulations(num_games: usize) -> SimulationStats {
    let mut guess_counts = Vec::with_capacity(num_games);

    let answers_words = read_file_into_lines("answers.txt").unwrap();
    let possible_words = read_file_into_lines("possible.txt").unwrap();

    let freq_map = create_freq_map_sigmoid(&answers_words, 10.0, 1e-6);

    // 設置進度條以視覺化模擬進度

    let pb = ProgressBar::new(num_games as u64);
    pb.set_style(
        ProgressStyle::with_template(
            "{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {pos}/{len} ({eta})",
        )
        .unwrap()
        .progress_chars("#>-"),
    );
    println!("正在執行 {} 次自動對戰模擬...", num_games);

    // 運行每一場遊戲
    for _ in 1..=num_games {
        pb.inc(1);

        // 創建一個新的Player（隨機秘密數字）和Guesser（初始10000候選項）
        let player = Player::new(&answers_words);
        let mut guesser = Guesser::new(possible_words.clone(), answers_words.clone());
        let mut guesses = 0;

        // 主遊戲循環：不斷猜測直到正確
        loop {
            let guess = guesser.next_guess(&freq_map);
            guesses += 1;
            let res = player.respond(&guess);

            // 如果A=5，表示所有5個字母都正確且位置也正確 -> 遊戲結束
            if res.iter().all(|r| *r == DigitEvaluationResult::Green) {
                break;
            }

            // 根據反饋更新候選範圍（篩選出能產生相同A/B反饋的數字）
            guesser.update(guess, &res);

            // 檢查候選範圍是否為空（如果為0表示邏輯錯誤）
            if guesser.remaining() == 0 {
                panic!("候選清單錯誤！");
            }
        }
        guess_counts.push(guesses);
    }

    pb.finish();

    // 計算統計指標
    let total: usize = guess_counts.iter().sum();
    let avg = total as f64 / num_games as f64;
    let min = *guess_counts.iter().min().unwrap();
    let max = *guess_counts.iter().max().unwrap();

    // 構建直方圖：統計每個猜測次數出現的頻率
    let mut hist: HashMap<usize, usize> = HashMap::new();
    for &g in &guess_counts {
        *hist.entry(g).or_insert(0) += 1;
    }

    SimulationStats {
        num_games,
        avg_guesses: avg,
        min_guesses: min,
        max_guesses: max,
        hist,
    }
}

/// 輸出美觀的 ASCII 統計圖表
///
/// 該函數以ASCII條形圖的方式展示猜測次數分布，
/// 幫助用戶直觀理解策略效能的分布特徵。
///
/// # 輸出格式示例
/// ```
/// === 猜測次數分布圖表（ASCII Bar Chart）===
/// 平均猜測次數：5.23 次 | 最少：4 次 | 最多：8 次
///
///  4 次猜測：  15 場  15.00% | ███
///  5 次猜測：  45 場  45.00% | ███████████████
///  ...
/// ```
pub fn print_chart(stats: &SimulationStats) {
    println!("\n=== 猜測次數分布圖表（ASCII Bar Chart）===");
    println!(
        "平均猜測次數：{:.2} 次 | 最少：{} 次 | 最多：{} 次\n",
        stats.avg_guesses, stats.min_guesses, stats.max_guesses
    );

    // 將直方圖的鍵進行排序
    let mut keys: Vec<usize> = stats.hist.keys().cloned().collect();
    keys.sort();

    // 找到最大的條形長度以進行標準化
    let max_count = *stats.hist.values().max().unwrap();
    let bar_width = 50; // 最大條形寬度（字符數）

    // 為每個猜測次數輸出一行
    for &k in &keys {
        let count = stats.hist[&k];
        // 根據比例計算當前條形的長度
        let bar_len = ((count as f64 / max_count as f64) * bar_width as f64).round() as usize;
        let bar = "█".repeat(bar_len);
        println!(
            "{:2} 次猜測：{:4} 場 {:6.2}% | {}",
            k,
            count,
            (count as f64 / stats.num_games as f64) * 100.0,
            bar
        );
    }
    println!("========================================");
}

fn read_file_into_lines(filename: &str) -> Result<Vec<String>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    // Collect all lines into Vec<String>, propagating any I/O errors
    let v = reader
        .lines()
        .map(|l| l.unwrap_or(String::new()))
        .collect::<Vec<String>>();

    Ok(v)
}
