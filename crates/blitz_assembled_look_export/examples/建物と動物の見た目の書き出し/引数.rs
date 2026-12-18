//! @explain @contract 起動引数を解析し、どのプロジェクトフォルダーへ、どの材料のソースルートから、既にあるファイルをどう扱って書くかを読み取る。
//! 相対パスは、利用者の作業ディレクトリを基準に絶対パスへ変換する。この入口で相対パスを絶対パスへ変換するのは、この1か所だけである。

use blitz_assembled_look_export::既存の見た目のプレハブの扱い;
use blitz_asset_compiler::ソースルート;
use blitz_file::絶対ディレクトリパス;

pub(super) const 使い方: &str = "使い方: cargo xtask building-prefabs --project <プロジェクトフォルダー> [--上書き] [--assets <材料のソースルート>]
  置ける建物と動物の見た目のプレハブを、ゲームと同じ組み立て規則で部品のモデルから組み、プロジェクトフォルダーの下の「素材/組んだ建物と動物」へ書く。
  同じアセットの識別子のファイルが既にあるときは、書かずに飛ばして報告する。--上書き を付けると、そのファイルを書き換える。
  相対パスは、コマンドを走らせた場所を基準にする。--assets を省くと、xtask がリポジトリの assets を渡す。
  終了コード: 0 は成功、1 は失敗(書く前の失敗なら何も書かない)、2 は引数の誤り。";

/// @explain 書き出しの指定とは、起動引数から読み取った、プロジェクトフォルダー・材料のソースルート・既存の扱いの組のことである。
pub(super) struct 書き出しの指定 {
    pub(super) プロジェクト: 絶対ディレクトリパス,
    pub(super) 材料のソースルート: ソースルート,
    pub(super) 既存の扱い: 既存の見た目のプレハブの扱い,
}

pub(super) fn try_parse引数(引数list: &[String]) -> Result<書き出しの指定, String> {
    let (mut プロジェクト, mut 材料) = (None, None);
    let mut 既存の扱い = 既存の見た目のプレハブの扱い::飛ばす;
    let mut 残りの引数 = 引数list.iter();
    while let Some(引数名) = 残りの引数.next() {
        let 格納先 = match 引数名.as_str() {
            "--上書き" => {
                既存の扱い = 既存の見た目のプレハブの扱い::書き換える;
                continue;
            }
            "--project" => &mut プロジェクト,
            "--assets" => &mut 材料,
            _ => return Err(format!("不明な引数: {引数名}")),
        };
        let 値 = 残りの引数.next().ok_or_else(|| format!("{引数名} の後に値が指定されていない"))?;
        if 格納先.replace(値.clone()).is_some() {
            return Err(format!("{引数名} が重複して指定されている"));
        }
    }
    let 必須の引数を取得する = |値: Option<String>, 引数名: &str| 値.ok_or_else(|| format!("{引数名} が指定されていない"));
    let try_to絶対ディレクトリパス = |値: String| 絶対ディレクトリパス::try_from起動引数(値).map_err(|エラー| エラー.to_string());
    Ok(書き出しの指定 {
        プロジェクト: try_to絶対ディレクトリパス(必須の引数を取得する(プロジェクト, "--project")?)?,
        材料のソースルート: ソースルート::ルートから組み立てる(try_to絶対ディレクトリパス(必須の引数を取得する(材料, "--assets")?)?),
        既存の扱い,
    })
}
