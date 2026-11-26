//! 書き手が組んだ3件を使い、全件を読める場合と、途中で切れた件や CRC-32 の合わない件がある場合を確かめる。

use std::error::Error;
use std::fs::{self, File};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{
    リリースバージョンの番号, 塊の識別子, 容れ物の書き込み済み情報, 容れ物のreadError, 容れ物の固定の識別値, 容れ物の見出し, 容れ物の読み込み結果, 読み書きする保存の形のバージョン, 識別子の付いた塊, 開発バージョンの番号, 頭と塊の列
};

const 見出し: 容れ物の見出し = 容れ物の見出し::from固定の識別値とバージョン(
    容れ物の固定の識別値::from8バイト(*b"BLITZTST"),
    読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(0)),
);

#[test]
fn 最後に採れる件を読む() -> Result<(), Box<dyn Error>> {
    let 最初の塊 = 識別子の付いた塊::from識別子とバイト列(塊の識別子::from番号(0), vec![10; 5]);
    let 目録から外す塊 = 識別子の付いた塊::from識別子とバイト列(塊の識別子::from番号(100), vec![20; 7]);
    let 次の塊 = 識別子の付いた塊::from識別子とバイト列(塊の識別子::from番号(1), vec![30; 11]);
    let 二件目の塊 = 識別子の付いた塊::from識別子とバイト列(塊の識別子::from番号(2), vec![40; 13]);
    let 三件目の塊 = 識別子の付いた塊::from識別子とバイト列(塊の識別子::from番号(50), vec![50; 17]);
    let 最初の列 = 頭と塊の列::from頭と塊list(vec![1], vec![最初の塊.clone(), 目録から外す塊, 次の塊.clone()]);
    let 二件目の列 = 頭と塊の列::from頭と塊list(vec![2], vec![次の塊.clone(), 二件目の塊.clone(), 最初の塊.clone()]);
    let 三件目の列 = 頭と塊の列::from頭と塊list(vec![3], vec![三件目の塊, 次の塊.clone(), 最初の塊, 二件目の塊, 次の塊]);

    let 最初の容れ物 = 最初の列.to件を1つだけ持つ容れ物(&見出し);
    let mut バイト列 = 最初の容れ物.バイト列list().concat();
    let 最初の件の終わり = バイト列.len();
    let 最初の書き込み済み情報 = 容れ物の書き込み済み情報::from件を1つだけ持つ容れ物(&最初の容れ物);
    let 二件目 = 最初の書き込み済み情報.to末尾へ足す件(&二件目の列);
    バイト列.extend(二件目.iterバイト列().flatten().copied());
    let 二件目の終わり = バイト列.len();
    let 二件目の書き込み済み情報 = 最初の書き込み済み情報.apply書いた件(&二件目);
    let 三件目 = 二件目の書き込み済み情報.to末尾へ足す件(&三件目の列);
    let 三件目の最初の塊の位置 = 二件目の終わり + 三件目.iterバイト列().take(2).map(|部分| 部分.len()).sum::<usize>();
    バイト列.extend(三件目.iterバイト列().flatten().copied());
    let 三件目の書き込み済み情報 = 二件目の書き込み済み情報.clone().apply書いた件(&三件目);

    assert_eq!(二件目の書き込み済み情報.ファイルの大きさ(), u64::try_from(二件目の終わり)?);
    assert_eq!(三件目の書き込み済み情報.ファイルの大きさ(), u64::try_from(バイト列.len())?);
    let 二件目の期待値 = 容れ物の読み込み結果::from頭と塊の列と書き込み済み情報(二件目の列, 二件目の書き込み済み情報);
    let 三件目の期待値 = 容れ物の読み込み結果::from頭と塊の列と書き込み済み情報(三件目の列, 三件目の書き込み済み情報);
    let ファイル = 一時ファイル::try_create()?;

    let 読んだ = 頭と塊の列::try_parse容れ物のバイト列(&バイト列, &見出し)?;
    assert_eq!(読んだ, 三件目の期待値);
    assert_eq!(ファイル.try_read容れ物(&バイト列)?, Ok(三件目の期待値));
    assert_eq!(読んだ.try_to塊の識別子の発行元()?.次の識別子を発行する().番号(), 101);

    for 終わり in 二件目の終わり..バイト列.len() {
        let 切った = &バイト列[..終わり];
        assert_eq!(頭と塊の列::try_parse容れ物のバイト列(切った, &見出し)?, 二件目の期待値, "切った位置 {終わり}");
        assert_eq!(ファイル.try_read容れ物(切った)??, 二件目の期待値, "切った位置 {終わり}");
    }
    for 終わり in 容れ物の見出し::バイト数..最初の件の終わり {
        let 切った = &バイト列[..終わり];
        assert_eq!(頭と塊の列::try_parse容れ物のバイト列(切った, &見出し), Err(容れ物のreadError::採れる件が無い), "切った位置 {終わり}");
        assert_eq!(ファイル.try_read容れ物(切った)?, Err(容れ物のreadError::採れる件が無い), "切った位置 {終わり}");
    }

    バイト列[三件目の最初の塊の位置] ^= 1;
    assert_eq!(頭と塊の列::try_parse容れ物のバイト列(&バイト列, &見出し)?, 二件目の期待値);
    assert_eq!(ファイル.try_read容れ物(&バイト列)??, 二件目の期待値);
    Ok(())
}

struct 一時ファイル(PathBuf);

impl 一時ファイル {
    fn try_create() -> Result<Self, Box<dyn Error>> {
        let 時刻 = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let パス = std::env::temp_dir().join(format!("blitz-container-{}-{時刻}.tmp", std::process::id()));
        drop(File::create_new(&パス)?);
        Ok(Self(パス))
    }

    fn try_read容れ物(&self, バイト列: &[u8]) -> std::io::Result<Result<容れ物の読み込み結果, 容れ物のreadError>> {
        fs::write(&self.0, バイト列)?;
        頭と塊の列::try_read容れ物のファイル(File::open(&self.0)?, &見出し)
    }
}

impl Drop for 一時ファイル {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
