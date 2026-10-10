//! OW4の1実行ぶんの解析と会計を、大規模世界の固定条件3回へ適用する。

use crate::acceptance::{アプリの起動指定, 描画フレーム数, 検収の実行名};
use crate::large_world_bench::大規模世界の計測指定;
use blitz_file::絶対ファイルパス;

use super::error::物量計測Error;
use super::run::try_起動引数で走らせる;
use crate::verify::検証の出力ルート;

const 反復回数: usize = 3;
const 検査名: 検収の実行名 = 検収の実行名::from定数("large_world_validation");
pub(super) fn try_測る(指定: &大規模世界の計測指定) -> Result<(), 物量計測Error> {
    let 出力ルート = 検証の出力ルート::fromリポジトリのルート();
    crate::release_build::try_計測用に構築する("large-world-bench").map_err(物量計測Error::計測用の構築が失敗した)?;
    let 出力先 = 出力ルート.置き場().大規模世界の固定経路の計測();
    出力先.このディレクトリ().try_ディレクトリを作る().map_err(|誤り| 物量計測Error::出力先を作れなかった {
        パス: 出力先.このディレクトリ().clone(), 誤り
    })?;
    let シェーダー入口 = crate::shader_copy::try_一時コピーを作る(出力ルート.置き場().大規模世界の固定経路の計測のシェーダー().このディレクトリ()).map_err(物量計測Error::シェーダーの一時コピーを作れなかった)?;
    let 検査候補数 = try_デバッグ実行で検査する(指定, &シェーダー入口)?;
    let 引数一覧 = crate::large_world_bench::launch::起動引数を作る(指定, &シェーダー入口);
    let 実行一覧 = (1..=反復回数).map(|回| try_起動引数で走らせる(出力先, &format!("large_world_{回}"), &引数一覧)).collect::<Result<Vec<_>, _>>()?;
    super::table::大規模世界を表示する(検査候補数, &実行一覧);
    Ok(())
}

fn try_デバッグ実行で検査する(指定: &大規模世界の計測指定, シェーダー入口: &絶対ファイルパス) -> Result<u64, 物量計測Error> {
    let 追加 = crate::large_world_bench::launch::ストリーミング計測の起動引数を作る(指定, シェーダー入口);
    let 参照: Vec<&str> = 追加.iter().map(String::as_str).collect();
    let フレーム数 = 描画フレーム数::new(指定.フレーム数);
    let 起動 = アプリの起動指定::fromシーンと計測の枚数(指定.シーン, フレーム数).選択肢をまとめて足す(&参照);
    super::validation::try_起動指定で検査する(&指定.アセットルート, 検査名, フレーム数, &起動)
}
