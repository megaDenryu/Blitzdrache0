//! 起動引数から、どのプロジェクトのどの世界を、どの材料でどこへベイクするかを読む。
//! 相対パスは作業ディレクトリを基準に絶対パスへ直す。ルートが決まるのはこの1か所である。

use blitz_chunk_editing_export::ソースルート;
use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

pub(super) const 使い方: &str = "使い方: cargo xtask bake-project --project <プロジェクトフォルダー> --world <世界のファイル(.blitzchunk)> --out <出力のフォルダー> [--assets <材料のソースルート>]
  出力のフォルダーの下に「実行時アセット」と「チャンクのソース」を作る。blitz_app の --asset-root には「実行時アセット」を渡す。
  --assets を省くと、リポジトリの assets を材料のソースルートにする。";

blitz_file::パスの木! {
    /// ベイクの出力のフォルダーの中身。
    pub(super) ベイクの出力のパス {
        /// ゲームが `--asset-root` で読む実行時アセット。
        実行時アセット: ディレクトリ(実行時アセットのフォルダーのパス) = "実行時アセット" {},
        /// アセットのコンパイラが読むチャンクのソース。書き出しが書き、ベイクが読む途中の形である。
        チャンクのソース: ディレクトリ(チャンクのソースのフォルダーのパス) = "チャンクのソース" {},
    }
}

blitz_file::パスの木! {
    /// このクレートのフォルダーから見たリポジトリ。
    リポジトリのパス {
        /// 既定の材料のソースルート。
        材料: ディレクトリ(材料のパス) = "assets" {},
    }
}

/// ベイクの指定とは、起動引数から読んだ、プロジェクトフォルダーと世界のファイルと出力のフォルダーと材料のソースルートの組のことである。
pub(super) struct ベイクの指定 {
    pub(super) プロジェクト: 絶対ディレクトリパス,
    pub(super) 世界のファイル: 絶対ファイルパス,
    pub(super) 出力: ベイクの出力のパス,
    pub(super) 材料のソースルート: ソースルート,
}

pub(super) fn try_引数一覧からベイクの指定を読む(全引数一覧: &[String]) -> Result<ベイクの指定, String> {
    let (mut プロジェクト, mut 世界, mut 出力, mut 材料) = (None, None, None, None);
    let mut 残り = 全引数一覧.iter();
    while let Some(名前) = 残り.next() {
        let 置く先 = match 名前.as_str() {
            "--project" => &mut プロジェクト,
            "--world" => &mut 世界,
            "--out" => &mut 出力,
            "--assets" => &mut 材料,
            _ => return Err(format!("知らない引数: {名前}")),
        };
        let 値 = 残り.next().ok_or_else(|| format!("{名前} の後に値が無い"))?;
        if 置く先.replace(値.clone()).is_some() {
            return Err(format!("{名前} が2回ある"));
        }
    }
    let 必須 = |値: Option<String>, 名前: &str| 値.ok_or_else(|| format!("{名前} が無い"));
    let ディレクトリ = |値: String| 絶対ディレクトリパス::try_from起動引数(値).map_err(|誤り| 誤り.to_string());
    let 材料のディレクトリ = match 材料 {
        Some(値) => ディレクトリ(値)?,
        None => 既定の材料のソースルート()?,
    };
    Ok(ベイクの指定 {
        プロジェクト: ディレクトリ(必須(プロジェクト, "--project")?)?,
        世界のファイル: 絶対ファイルパス::try_from起動引数(必須(世界, "--world")?).map_err(|誤り| 誤り.to_string())?,
        出力: ベイクの出力のパス::ルートから組み立てる(ディレクトリ(必須(出力, "--out")?)?),
        材料のソースルート: ソースルート::ルートから組み立てる(材料のディレクトリ),
    })
}

// このクレートのフォルダー(crates/blitz_chunk_editing_export)の2つ上がリポジトリのルートである。
fn 既定の材料のソースルート() -> Result<絶対ディレクトリパス, String> {
    let クレート = 絶対ディレクトリパス::try_fromビルド時に埋め込んだパス(env!("CARGO_MANIFEST_DIR")).map_err(|誤り| 誤り.to_string())?;
    let リポジトリ = クレート.親のディレクトリ().and_then(|親| 親.親のディレクトリ()).ok_or("リポジトリのルートを見つけられない")?;
    Ok(リポジトリのパス::ルートから組み立てる(リポジトリ).材料().このディレクトリ().clone())
}
