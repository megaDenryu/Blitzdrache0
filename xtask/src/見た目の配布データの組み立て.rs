//! @explain @purpose @see 建物と動物の見た目の配布データを組む。ブリッツランチャーが新しく作るプロジェクトへ写すデータであり、エディターの実行ファイルの隣に置く。
//!
//! 組むのは、インストーラーの組み立て・試遊のビルド・開発用のコマンド `editor-looks` の3つである。`editor-looks` は、`cargo run` などで組んだ開発用のエディター(いまのビルドが使っている出力の木の `debug` と、在れば `release`)の隣へ置く。置かないと、開発用のエディターでランチャーの「新しく作る」が配布データの無い理由で止まるためである。
//! 書き出しの本体は `blitz_assembled_look_export` の example `見た目の配布データ` にあり、xtask は子プロセスとして起動する。xtask が書き出しのクレートとその依存クレートに依存しないようにするためである。
//! 参照: `_doc/設計/置いた建物と動物を部品のモデルで描く実装の設計.md`「見た目の配布データの場所」。

use std::fmt;
use std::process::{Command, ExitCode, ExitStatus};

use blitz_file::{ファイル名, ルートの生成Error, 名前の生成Error, 相対ディレクトリパス, 絶対ディレクトリパス, 絶対ファイルパス};

use crate::verify::コード健康診断の出力ルート;
use crate::リポジトリのパス::リポジトリの中の木を組み立てる;

const 書き出しのクレート名: &str = "blitz_assembled_look_export";
const 書き出しのプログラム名: &str = "見た目の配布データ";

/// @explain `editor-looks` コマンド: 開発用の実行ファイルの隣へ配布データを組み、置いた場所を表示する。
pub(crate) fn 開発用の実行ファイルの隣へ配布データを組む() -> ExitCode {
    match try_開発用の実行ファイルの隣へ組む() {
        Ok(ファイルlist) => {
            for ファイル in &ファイルlist {
                println!("[xtask] editor-looks: 見た目の配布データを置いた: {ファイル}");
            }
            ExitCode::SUCCESS
        }
        Err(失敗) => {
            eprintln!("[xtask] editor-looks: {失敗}");
            ExitCode::FAILURE
        }
    }
}

fn try_開発用の実行ファイルの隣へ組む() -> Result<Vec<絶対ファイルパス>, 見た目の配布データの組み立てError> {
    let 出力先 = コード健康診断の出力ルート::fromリポジトリのルート()
        .try_いま使っている出力の木の出力先()
        .map_err(見た目の配布データの組み立てError::出力の木を決められなかった)?;
    let リリース = 出力先.リリースの成果物();
    let リリースのフォルダー = リリース.このディレクトリ().在るか().then(|| リリース.このディレクトリ().clone());
    std::iter::once(出力先.デバッグの成果物().このディレクトリ().clone())
        .chain(リリースのフォルダー)
        .map(|配布先| try_配布データを組む(&配布先))
        .collect()
}

/// @explain @contract 配布先のフォルダーへ配布データを組み、書いたファイルを返す。失敗したら、前からあるデータを組んだものとして扱わない。
pub(crate) fn try_配布データを組む(配布先: &絶対ディレクトリパス) -> Result<絶対ファイルパス, 見た目の配布データの組み立てError> {
    let 材料 = リポジトリの中の木を組み立てる().ソースアセットフォルダー().このディレクトリ().clone();
    let 結果 = Command::new("cargo")
        .args(["run", "-p", 書き出しのクレート名, "--example", 書き出しのプログラム名, "--"])
        .arg(配布先.外部の道具へ渡すパス())
        .arg(材料.外部の道具へ渡すパス())
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(見た目の配布データの組み立てError::起動できなかった)?;
    if !結果.status.success() {
        return Err(見た目の配布データの組み立てError::書き出しが失敗した(結果.status));
    }
    // @contract 書き手は読み手と同じ位置の型で決めたファイル名だけを返す。ディレクトリや絶対パスを受け取らない。
    let 表記 = String::from_utf8(結果.stdout).map_err(見た目の配布データの組み立てError::名前を読めない)?;
    let 名前 = ファイル名::try_new(表記.trim_end().to_owned()).map_err(見た目の配布データの組み立てError::名前が使えない)?;
    let 出力 = 配布先.相対ファイルパスを繋ぐ(&相対ディレクトリパス::根().ファイル(名前));
    if !出力.在るか() {
        return Err(見た目の配布データの組み立てError::書いたデータが無い(出力));
    }
    Ok(出力)
}

#[derive(Debug)]
pub(crate) enum 見た目の配布データの組み立てError {
    出力の木を決められなかった(ルートの生成Error),
    起動できなかった(std::io::Error),
    書き出しが失敗した(ExitStatus),
    名前を読めない(std::string::FromUtf8Error),
    名前が使えない(名前の生成Error),
    書いたデータが無い(絶対ファイルパス),
}

impl std::error::Error for 見た目の配布データの組み立てError {}

impl fmt::Display for 見た目の配布データの組み立てError {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::出力の木を決められなかった(理由) => write!(書き手, "いまのビルドが使っている出力の木を決められなかった: {理由}"),
            Self::起動できなかった(理由) => write!(書き手, "{書き出しのクレート名} の example {書き出しのプログラム名} を起動できなかった: {理由}"),
            Self::書き出しが失敗した(状態) => write!(書き手, "配布データを組めなかった({状態})。理由は上に出した書き出しの行にある"),
            Self::名前を読めない(理由) => write!(書き手, "書き出しが返したファイル名を UTF-8 として読めなかった: {理由}"),
            Self::名前が使えない(理由) => write!(書き手, "書き出しが返したファイル名を使えない: {理由}"),
            Self::書いたデータが無い(出力) => write!(書き手, "書き出したデータが見つからない: {出力}"),
        }
    }
}
