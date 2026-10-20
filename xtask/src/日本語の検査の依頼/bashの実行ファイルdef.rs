//! Bashの実行ファイル: Gemini を呼び出すスクリプトを動かす bash。Windows では Git for Windows の bash を、Program Files の下から探す。
//!
//! 名前だけで `bash` を起動しないのは、Windows で名前だけを渡すと、Rust の子プロセスの起動のしかたが PATH より先に System32 を探し、WSL の `bash.exe` を起動するためである。
//! WSL の bash では、Windows のパスで書いたスクリプトも作業ディレクトリも読めない。PowerShell から agy を直に起動すると応答しないまま止まるため、bash を通すこと自体は欠かせない。
//! Windows 以外では、同じ場所に無ければ PATH から `bash` を探す。

use std::process::Command;

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

blitz_file::パスの木! {
    /// Windows がプログラムを入れるディレクトリ(環境変数 `ProgramFiles` が指すもの)の中で、Git for Windows が入るもの。
    プログラムを入れるディレクトリのパス {
        /// Git for Windows を入れたディレクトリ。
        git: ディレクトリ(Gitを入れたディレクトリのパス) = "Git" {
            /// Git for Windows の実行ファイルを置くディレクトリ。
            実行ファイル: ディレクトリ(Gitの実行ファイルのディレクトリのパス) = "bin" {
                /// Git for Windows に付いてくる bash。
                bash: ファイル = "bash.exe",
            },
        },
    }
}

/// プログラムを入れるディレクトリを指す環境変数。64ビットの Windows で32ビットのプロセスから見ると `ProgramFiles` は別の場所を指すため、`ProgramW6432` も見る。
const プログラムを入れるディレクトリの環境変数一覧: [&str; 2] = ["ProgramFiles", "ProgramW6432"];

/// スクリプトを動かす bash。
pub(crate) enum Bashの実行ファイル {
    Gitに付いてくるもの(絶対ファイルパス),
    パスから探すもの,
}

impl Bashの実行ファイル {
    /// Git for Windows の bash を探す。見つからなければ、Windows では無し、Windows 以外では PATH から探すものにする。
    pub(crate) fn find環境から() -> Option<Self> {
        let gitに付いてくるもの = プログラムを入れるディレクトリの環境変数一覧
            .iter()
            .filter_map(|変数名| 絶対ディレクトリパス::try_from環境変数(変数名).ok())
            .map(|置き場| プログラムを入れるディレクトリのパス::ルートから組み立てる(置き場).git().実行ファイル().bash().clone())
            .find(絶対ファイルパス::在るか);
        match gitに付いてくるもの {
            Some(実行ファイル) => Some(Self::Gitに付いてくるもの(実行ファイル)),
            None if cfg!(windows) => None,
            None => Some(Self::パスから探すもの),
        }
    }

    /// この bash を起動するコマンド。引数はまだ付けていない。
    pub(crate) fn toコマンド(&self) -> Command {
        match self {
            Self::Gitに付いてくるもの(実行ファイル) => Command::new(実行ファイル.外部の道具へ渡すパス()),
            Self::パスから探すもの => Command::new("bash"),
        }
    }
}
