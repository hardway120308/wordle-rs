//! === src/game/mod.rs ===
//!
//! 遊戲核心模塊
//!
//! 包含所有遊戲相關的子模塊：
//! - guesser: AI智能猜測引擎（使用最大熵策略）
//! - player: 秘密數字持有者
//! - tools: 工具函數（計算A/B、生成候選項等）

mod guesser;
mod player;
mod tools;

pub use guesser::Guesser;
pub use player::Player;
pub use tools::DigitEvaluationResult;
