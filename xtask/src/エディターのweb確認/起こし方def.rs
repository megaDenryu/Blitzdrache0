//! @explain 起こし方: 画面なしで起こすエディターに、Web の編集ファイルの自動保存を使わせるかと、そのためにエディターへ足す引数。

/// @coupled エディターへ渡す、Web の編集ファイルの自動保存を使う引数。エディターの画面なしの起動(`crates/blitz_editor/src/画面なしの起動def.rs` の `自動保存の語`)と同じ語である。
const 自動保存の引数: &str = "--autosave";

/// @explain 起こし方とは、エディターの自動保存を使うかどうかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 起こし方 {
    自動保存を使わない,
    自動保存を使う,
}

impl 起こし方 {
    /// @explain 画面なしの引数とプロジェクトフォルダーの後ろへ足す引数。
    pub(super) fn 追加の引数(self) -> &'static [&'static str] {
        match self {
            Self::自動保存を使わない => &[],
            Self::自動保存を使う => &[自動保存の引数],
        }
    }
}
