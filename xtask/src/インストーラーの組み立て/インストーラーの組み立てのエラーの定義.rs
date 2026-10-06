//! インストーラーの組み立てが返す型付きエラー。破れうる前提を選択肢で数え上げ、何が足りないか・どこで止まったかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。様式は`release_build/error.rs`に倣う。
//! 道具が無い選択肢は、入れる手順を文言に持つ。利用者が次に打つコマンドをそのまま読めるようにするためである。

use std::path::PathBuf;
use std::process::ExitStatus;

use super::パッケージ名の定義::パッケージ名;

#[derive(Debug)]
pub(crate) enum インストーラーの組み立てのエラー {
    リポジトリルートを求められなかった { 誤り: std::io::Error },
    エディターの実行ファイルのクレートが無い { クレート名: パッケージ名, 探したマニフェストのパス: PathBuf },
    InnoSetupのコンパイラが無い,
    ライセンス表示を作る道具が無い,
    ワークスペースのクレートを読めなかった { パス: PathBuf, 誤り: std::io::Error },
    パッケージ名として受けられない { 名前: String },
    数字だけの版を取り出せない { 版: &'static str },
    ビルドの道具cargoを起こせなかった { 工程: &'static str, 誤り: std::io::Error },
    リリースのビルドが失敗した { 終了状態: ExitStatus },
    組んだ実行ファイルが無い { パス: PathBuf },
    置き場所を作れなかった { パス: PathBuf, 誤り: std::io::Error },
    ライセンス表示の生成が失敗した { 終了状態: ExitStatus, 標準エラー: String },
    ライセンスを決められなかったクレートがある { クレート名の一覧: Vec<パッケージ名> },
    InnoSetupのコンパイラを起こせなかった { 誤り: std::io::Error },
    InnoSetupのコンパイラが失敗した { 終了状態: ExitStatus },
}

impl std::error::Error for インストーラーの組み立てのエラー {}

impl std::fmt::Display for インストーラーの組み立てのエラー {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::リポジトリルートを求められなかった { 誤り } => write!(書き手, "リポジトリのルートの絶対パスを求められなかった: {誤り}"),
            Self::エディターの実行ファイルのクレートが無い {
                クレート名, 探したマニフェストのパス
            } => write!(
                書き手,
                "エディターの実行ファイルのクレート {クレート名} が無い({} が見つからない)。インストーラーが組む対象がまだ作られていない",
                探したマニフェストのパス.display()
            ),
            Self::InnoSetupのコンパイラが無い => write!(書き手, "Inno Setup 6 のコンパイラ(ISCC.exe)が PATH にも既定のインストール先にも無い。`winget install JRSoftware.InnoSetup` で入れてから実行し直す"),
            Self::ライセンス表示を作る道具が無い => write!(書き手, "第三者のライセンス表示を作る cargo-about が無い。`cargo install cargo-about --locked --features cli` で入れてから実行し直す"),
            Self::ワークスペースのクレートを読めなかった { パス, 誤り } => write!(書き手, "ワークスペースのクレートの宣言を読めなかった({}): {誤り}", パス.display()),
            Self::パッケージ名として受けられない { 名前 } => write!(書き手, "パッケージ名として受けられない名前「{名前}」を読んだ(英数字と - と _ だけから成り、数字で始まらない名前が要る)"),
            Self::数字だけの版を取り出せない { 版 } => write!(書き手, "版「{版}」から数字だけの版を取り出せない(1から4個の数字をピリオドで区切った形が要る)"),
            Self::ビルドの道具cargoを起こせなかった { 工程, 誤り } => write!(書き手, "{工程}でcargoを起動できなかった: {誤り}"),
            Self::リリースのビルドが失敗した { 終了状態 } => write!(書き手, "エディターの release のビルドが失敗した({終了状態})"),
            Self::組んだ実行ファイルが無い { パス } => write!(書き手, "release のビルドは成功したが、実行ファイル {} が無い", パス.display()),
            Self::置き場所を作れなかった { パス, 誤り } => write!(書き手, "インストーラーの置き場所 {} を作れなかった: {誤り}", パス.display()),
            Self::ライセンス表示の生成が失敗した { 終了状態, 標準エラー } => write!(書き手, "cargo about generate が失敗した({終了状態})\n{標準エラー}"),
            Self::ライセンスを決められなかったクレートがある { クレート名の一覧 } => write!(
                書き手,
                "ライセンスを決められず、表示から抜けた第三者のクレートがある: {}。installer/notices/about.toml の clarify で本文を示すか、依存を見直す",
                クレート名の一覧.iter().map(パッケージ名::to_string).collect::<Vec<_>>().join(", ")
            ),
            Self::InnoSetupのコンパイラを起こせなかった { 誤り } => write!(書き手, "ISCC.exe を起動できなかった: {誤り}"),
            Self::InnoSetupのコンパイラが失敗した { 終了状態 } => write!(書き手, "ISCC.exe が失敗した({終了状態})"),
        }
    }
}
