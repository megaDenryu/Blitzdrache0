//! @purpose @explain 記録されるファイルの役割: ビルドの記録が内容の識別値を書き残す、開発中のビルド出力先のファイルの5つの役割。
//!
//! 標準ライブラリのDLLを1つの役割にするのは、2つのエディターの実行ファイルとゲームのDLLと共有DLLが、取り込みの表で同じ1つの標準ライブラリのDLLを指すためである。
//! 本体のエディターの実行ファイルと開発用のエディターの実行ファイルを別の役割にするのは、どちらもゲームのDLLを読み込む実行ファイルとして同じビルドフォルダーに並び、読み込み器が、動いている実行ファイルを名前で見分けて、その役割の記載と照らし合わせるためである。
//! 見出しは、ビルドの記録の文字列の中で役割の行の先頭に書く名前である。

use std::fmt;

/// @explain ビルドの記録が内容の識別値を書き残すファイルの役割。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum 記録されるファイルの役割Kind {
    エディターの実行ファイル,
    /// @explain 開発用のエディターの実行ファイル(`blitz_editor_dev`)。
    開発用のエディターの実行ファイル,
    /// @explain エディターとゲームのDLLが共に使う、エンジンの共有DLL。
    エンジンの共有DLL,
    /// @explain 再生のたびに読み込む、ゲームのDLL。
    ゲームのDLL,
    /// @explain 上の4つが共に取り込む、標準ライブラリのDLL。
    標準ライブラリのDLL,
}

impl 記録されるファイルの役割Kind {
    /// @explain 5つの役割を、ビルドの記録に書く順に並べたもの。
    pub const 全部: [Self; 5] = [Self::エディターの実行ファイル, Self::開発用のエディターの実行ファイル, Self::エンジンの共有DLL, Self::ゲームのDLL, Self::標準ライブラリのDLL];

    /// @explain ビルドの記録の役割の行の先頭に書く名前。
    pub const fn 見出し(self) -> &'static str {
        match self {
            Self::エディターの実行ファイル => "エディターの実行ファイル",
            Self::開発用のエディターの実行ファイル => "開発用のエディターの実行ファイル",
            Self::エンジンの共有DLL => "エンジンの共有DLL",
            Self::ゲームのDLL => "ゲームのDLL",
            Self::標準ライブラリのDLL => "標準ライブラリのDLL",
        }
    }

    // @explain @contract 見出しの文字から役割を探す。ビルドの記録を読み取る処理だけが呼ぶ。
    pub(crate) fn parse見出し(見出し: &str) -> Option<Self> {
        Self::全部.into_iter().find(|役割| 役割.見出し() == 見出し)
    }
}

impl fmt::Display for 記録されるファイルの役割Kind {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(self.見出し())
    }
}
