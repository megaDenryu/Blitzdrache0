//! @explain @coupled @purpose 開発中のビルドだけのクレート名: 開発中のビルドだけが使うクレートの名前を1か所にまとめた定数。
//! 共有DLLの依存の包含の検査・開発中のビルドを組むコマンドは、どれもここを読む。
//! 名前が複数箇所に書かれると、クレートの名前を改めたときに1か所が漏れて、検査が別のクレートを見たまま通るためである。

/// @explain @purpose エンジンの共有DLLを組むクレートの名前の字面。DLLのファイル名を `concat!` で導くために、リテラルへ展開するマクロで持つ。
macro_rules! 共有DLLのクレート名の字面 {
    () => {
        "blitz_engine_shared"
    };
}
macro_rules! ゲームのDLLのクレート名の字面 {
    () => {
        "blitz_game_rules_dll"
    };
}
pub(crate) use ゲームのDLLのクレート名の字面;
pub(crate) use 共有DLLのクレート名の字面;

pub(crate) const 共有DLLのクレート名: &str = 共有DLLのクレート名の字面!();
pub(crate) const ゲームのDLLのクレート名: &str = ゲームのDLLのクレート名の字面!();
