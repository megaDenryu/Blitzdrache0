//! キーの操作: キーを1つ押すか離すかの1回。人のキーの出来事(winit)からも、開発用の実行ファイルが外から与える台本からも作り、入力状態へ同じ道で反映する。
//! キーを winit の `KeyCode` で表すのは、人のキーの出来事が運ぶ値と同じ値にするためである。winit の出来事そのもの(`KeyEvent`)は winit の外から作れないので、台本はこの値を作る。

use winit::keyboard::KeyCode;

/// キーの操作とは、キーを1つ押すか、離すかの1回のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum キーの操作 {
    /// キーを押す。
    押す(KeyCode),
    /// キーを離す。
    離す(KeyCode),
}
