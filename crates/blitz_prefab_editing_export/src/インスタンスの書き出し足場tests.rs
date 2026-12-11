use super::try_配置する物;
use super::置き方の計画Error;
use blitz_prefab_editing_core::{アセットの識別子, ゲームオブジェクト, ゲームオブジェクトの名前, ゲームオブジェクトの識別子};

#[test]
fn 配置できないインスタンスの識別子を返す() -> Result<(), Box<dyn std::error::Error>> {
    let 識別子 = ゲームオブジェクトの識別子::from番号(12);
    let 物 = ゲームオブジェクト::プレハブのインスタンス {
        名前: ゲームオブジェクトの名前::try_from文字列("机")?,
        ローカル変換: Default::default(),
        参照先: アセットの識別子::try_from表記("00000000000000000000000000000001")?,
    };
    assert_eq!(try_配置する物(識別子, &物), Err(置き方の計画Error::プレハブのインスタンスを書き出せない(識別子)));
    Ok(())
}
