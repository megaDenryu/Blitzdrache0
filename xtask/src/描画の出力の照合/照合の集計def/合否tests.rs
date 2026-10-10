use super::super::基準のラベルdef::基準のラベル;
use super::super::照合errordef::描画の出力の照合Error;
use super::照合の集計;

#[test]
fn 違反が零件なら合格する() -> Result<(), 描画の出力の照合Error> {
    let ラベル = 基準のラベル::try_new("before")?;
    assert!(照合の集計::default().try_to結末(&ラベル).is_ok());
    Ok(())
}

#[test]
fn 違反が一件なら失敗する() -> Result<(), 描画の出力の照合Error> {
    let ラベル = 基準のラベル::try_new("before")?;
    let mut 集計 = 照合の集計::default();
    集計.入口の違反を足す("基準に入口が無い");
    assert!(matches!(集計.try_to結末(&ラベル), Err(描画の出力の照合Error::照合の違反があった { 件数: 1 })));
    Ok(())
}
