//! キーの操作: キーを1つ押すか離すかの1回分の操作。人がキーを操作したときのイベント(winit)からも、開発用の実行ファイルが外から与える台本からも作り、入力状態へ同じ道で反映する。
//! キーを winit の `KeyCode` で表すのは、winit のキーイベントが持つ値と同じ型にするためである。winit のイベントそのもの(`KeyEvent`)は winit の外から作れないため、台本はこの型を作る。

use winit::keyboard::KeyCode;

/// キーの操作とは、キーを1つ押す、または離す1回分の操作のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum キーの操作 {
    /// キーを押す。
    押す(KeyCode),
    /// キーを離す。
    離す(KeyCode),
}
