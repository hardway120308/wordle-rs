mod game;
mod stat;

fn main() {
    println!("=== Wordke ===");

    // 運行100場自動對戰模擬，並收集統計數據

    let stats = stat::run_simulations(1000);

    // 輸出基本統計信息
    println!("總遊戲數：{} 場", stats.num_games);
    println!("平均猜測次數：{:.2} 次", stats.avg_guesses);
    println!("最少猜測：{} 次", stats.min_guesses);
    println!("最多猜測：{} 次", stats.max_guesses);

    // 輸出ASCII統計圖表，展示猜測次數分布
    stat::print_chart(&stats);
}
