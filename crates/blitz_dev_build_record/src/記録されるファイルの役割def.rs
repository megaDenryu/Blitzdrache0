//! 記録されるファイルの役割: ビルドの記録が内容の識別値を書き残す、開発中のビルドの置き場のファイルの4つの役割。
//!
//! 標準ライブラリのDLLを1つの役割にするのは、エディターの実行ファイルとゲームのDLLと共有DLLが、取り込みの表で同じ1つの標準ライブラリのDLLを指すためである。
//! 見出しは、ビルドの記録の文字の形で役割の行の先頭に書く名前である。

use std::fmt;

/// ビルドの記録が内容の識別値を書き残すファイルの役割。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum 記録されるファイルの役割Kind {
    /// 動いているエディターの実行ファイル。
    エディターの実行ファイル,
    /// エディターとゲームのDLLが共に使う、エンジンの共有DLL。
    エンジンの共有DLL,
    /// 再生のたびに読み込む、ゲームのDLL。
    ゲームのDLL,
    /// 上の3つが共に取り込む、標準ライブラリのDLL。
    標準ライブラリのDLL,
}

impl 記録されるファイルの役割Kind {
    /// 4つの役割を、ビルドの記録に書く順に並べたもの。
    pub const 全部: [Self; 4] = [Self::エディターの実行ファイル, Self::エンジンの共有DLL, Self::ゲームのDLL, Self::標準ライブラリのDLL];

    /// ビルドの記録の役割の行の先頭に書く名前。
    pub const fn 見出し(self) -> &'static str {
        match self {
            Self::エディターの実行ファイル => "エディターの実行ファイル",
            Self::エンジンの共有DLL => "エンジンの共有DLL",
            Self::ゲームのDLL => "ゲームのDLL",
            Self::標準ライブラリのDLL => "標準ライブラリのDLL",
        }
    }

    // 見出しの文字から役割を探す。ビルドの記録を読み取る処理だけが呼ぶ。
    pub(crate) fn parse見出し(見出し: &str) -> Option<Self> {
        Self::全部.into_iter().find(|役割| 役割.見出し() == 見出し)
    }
}

impl fmt::Display for 記録されるファイルの役割Kind {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(self.見出し())
    }
}
