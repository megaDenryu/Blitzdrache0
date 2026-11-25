//! 画像の取り込みと画像のコマンドの実測足場: コアの画像を足す側の費用を release で測る書き捨てのコード。測った結果を作戦の案の7.1へ写したら消す。
//! 測るものは4つである。(1) 4096四方の PNG の `画像::try_from符号化したバイト列`。(2) 20000四方の頭を持つ PNG を、画素を確保せずに断るまでの時間と、断った理由。(3) `画像::from一色` の4096四方。
//! (4) 画像を足すコマンドと、画像の区画を書き換えるコマンド(64区画と4096区画)の、確認・適用・取り消し。
//! 回し方は作戦の案の7.1のとおり、1回の起動の中で初回1回と続けて15回を測り、初回と15回の中央値を出す。3回の起動の中央値は、走らせた側が求める。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/作戦の案.md` の7.1、`境目の契約の設計.md` の判断12と U2a の節。

use std::collections::BTreeMap;
use std::io::Cursor;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use blitz_editor_core::編集できるファイル;
use blitz_model_editing_core::{モデルCommand, モデルのファイル, 区画の位置, 書き換える区画Map, 画像, 画像Command, 画像の区画, 画像の名前, 画像の寸法, 画像の復号Error, 画素の色};
use image::{ImageFormat, Rgba, RgbaImage};

type 実行の失敗 = Box<dyn std::error::Error>;

const 測る回数: usize = 15;
const 大きい一辺: u32 = 4096;

fn main() -> ExitCode {
    match 測る() {
        Ok(()) => ExitCode::SUCCESS,
        Err(理由) => {
            println!("失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn 測る() -> Result<(), 実行の失敗> {
    let png = calc4096四方のpngのバイト列()?;
    println!("4096四方の PNG のバイト数: {}", png.len());
    print測った時間("(1) 4096四方の PNG の取り込み", &png, |バイト列| 取り込みを一回測る(バイト列))?;
    print上限を超えるpngを断る時間()?;
    let 灰色 = 画素の色::default().with赤(128).with緑(128).with青(128);
    print測った時間("(3) 4096四方の一色の画像を作る", &calc4096四方の寸法(), |寸法| Ok(時間を測る(|| 画像::from一色(*寸法, 灰色))))?;
    let 足す前のファイル = モデルのファイル::default();
    let 画像を足す = calc画像を足すコマンド(&足す前のファイル)?;
    printコマンドの確認と適用と取り消しの時間("(4a) 画像を足す", &足す前のファイル, &画像を足す)?;
    let 足した後のファイル = apply確かめたコマンド(足す前のファイル, &画像を足す)?;
    for 区画の数の一辺 in [8, 64] {
        let 名前 = format!("(4b) 画像の区画を書き換える({}区画)", 区画の数の一辺 * 区画の数の一辺);
        printコマンドの確認と適用と取り消しの時間(&名前, &足した後のファイル, &calc区画を書き換えるコマンド(&足した後のファイル, 区画の数の一辺)?)?;
    }
    Ok(())
}

// 同じ材料で初回1回と続けて15回を測り、初回と15回の中央値を出す。
fn print測った時間<材料>(名前: &str, 材料: &材料, 一回測る: impl Fn(&材料) -> Result<Duration, 実行の失敗>) -> Result<(), 実行の失敗> {
    let 初回 = 一回測る(材料)?;
    let mut 時間list = Vec::with_capacity(測る回数);
    for _ in 0..測る回数 {
        時間list.push(一回測る(材料)?);
    }
    println!("{名前}: 初回 {:.3} ms・続けて{測る回数}回の中央値 {:.3} ms", ミリ秒(初回), ミリ秒(calc中央値(&mut 時間list)));
    Ok(())
}

fn 取り込みを一回測る(バイト列: &[u8]) -> Result<Duration, 実行の失敗> {
    let 始め = Instant::now();
    let 取り込んだ画像 = 画像::try_from符号化したバイト列(バイト列)?;
    let 時間 = 始め.elapsed();
    if 取り込んだ画像.寸法() != calc4096四方の寸法() {
        return Err(format!("取り込んだ画像の寸法が4096四方でない: {:?}", 取り込んだ画像.寸法()).into());
    }
    Ok(時間)
}

fn print上限を超えるpngを断る時間() -> Result<(), 実行の失敗> {
    let バイト列 = calc頭だけ20000四方のpngのバイト列()?;
    let mut 時間list = Vec::with_capacity(測る回数 + 1);
    let mut 断った理由 = String::new();
    for _ in 0..=測る回数 {
        let 始め = Instant::now();
        let 結果 = 画像::try_from符号化したバイト列(&バイト列);
        時間list.push(始め.elapsed());
        断った理由 = match 結果 {
            Err(理由 @ 画像の復号Error::寸法が範囲の外(_)) => 理由.to_string(),
            Err(理由) => return Err(format!("寸法が範囲の外でない理由で断った: {理由}").into()),
            Ok(_) => return Err("20000四方の PNG を断らなかった".into()),
        };
    }
    let 初回 = 時間list.remove(0);
    println!(
        "(2) 20000四方の PNG を断る: 初回 {:.3} ms・続けて{測る回数}回の中央値 {:.3} ms・断った理由「{断った理由}」",
        ミリ秒(初回),
        ミリ秒(calc中央値(&mut 時間list))
    );
    Ok(())
}

// 確認・適用・取り消しを、それぞれ初回1回と続けて15回測る。ファイルの複製は測る時間に入れない。取り消した後のファイルが適用の前と等しいことも確かめる。
fn printコマンドの確認と適用と取り消しの時間(名前: &str, ファイル: &モデルのファイル, コマンド: &モデルCommand) -> Result<(), 実行の失敗> {
    let mut 確認list = Vec::with_capacity(測る回数 + 1);
    let mut 適用list = Vec::with_capacity(測る回数 + 1);
    let mut 取り消しlist = Vec::with_capacity(測る回数 + 1);
    for _ in 0..=測る回数 {
        let 複製 = ファイル.clone();
        let 始め = Instant::now();
        let 確かめた適用 = 複製.checkコマンド(コマンド)?;
        確認list.push(始め.elapsed());
        let 始め = Instant::now();
        let (適用した後, 取り消しの材料, ()) = 複製.apply確かめた適用(確かめた適用).分解する();
        適用list.push(始め.elapsed());
        let 始め = Instant::now();
        let (戻した後, ()) = 適用した後.apply取り消しの材料(取り消しの材料).分解する();
        取り消しlist.push(始め.elapsed());
        if &戻した後 != ファイル {
            return Err(format!("{名前}: 取り消した後のファイルが適用の前と違う").into());
        }
    }
    for (段, 時間list) in [("確認", &mut 確認list), ("適用", &mut 適用list), ("取り消し", &mut 取り消しlist)] {
        let 初回 = 時間list.remove(0);
        println!("{名前}の{段}: 初回 {:.3} ms・続けて{測る回数}回の中央値 {:.3} ms", ミリ秒(初回), ミリ秒(calc中央値(時間list)));
    }
    Ok(())
}

fn apply確かめたコマンド(ファイル: モデルのファイル, コマンド: &モデルCommand) -> Result<モデルのファイル, 実行の失敗> {
    let 確かめた適用 = ファイル.checkコマンド(コマンド)?;
    let (適用した後, _, ()) = ファイル.apply確かめた適用(確かめた適用).分解する();
    Ok(適用した後)
}

fn calc画像を足すコマンド(ファイル: &モデルのファイル) -> Result<モデルCommand, 実行の失敗> {
    Ok(モデルCommand::画像(画像Command::画像を足す {
        画像: ファイル.名前付きの画像map().次に発行する識別子(),
        名前: 画像の名前::try_from文字列("実測の画像")?,
        中身: 画像::from一色(calc4096四方の寸法(), 画素の色::default()),
    }))
}

// 左上から、一辺に区画の数の一辺だけ並ぶ正方形の範囲の区画を、白い区画へ差し替えるコマンド。区画は測る前に作る。
fn calc区画を書き換えるコマンド(ファイル: &モデルのファイル, 区画の数の一辺: u16) -> Result<モデルCommand, 実行の失敗> {
    let Some((画像, _)) = ファイル.名前付きの画像map().iter画像().next() else {
        return Err("書き換える画像が無い".into());
    };
    let 一辺 = 画像の区画::一辺の画素の数;
    let 区画の寸法 = 画像の寸法::default().try_with幅(u32::from(一辺))?.try_with高さ(u32::from(一辺))?;
    let 白 = 画素の色::default().with赤(255).with緑(255).with青(255);
    let mut 区画map = BTreeMap::new();
    for 行 in 0..区画の数の一辺 {
        for 列 in 0..区画の数の一辺 {
            let 画素 = 白.成分().repeat(usize::from(一辺) * usize::from(一辺)).into_boxed_slice();
            区画map.insert(区画の位置::default().with列(列).with行(行), Arc::new(画像の区画::try_from寸法と画素(区画の寸法, 画素)?));
        }
    }
    Ok(モデルCommand::画像(画像Command::画像の区画を書き換える {
        画像,
        区画map: 書き換える区画Map::try_from区画map(区画map)?,
    }))
}

// 画素ごとに違う色の4096四方の PNG。圧縮で小さくなりすぎないように、座標の下位の8ビットから色を作る。
fn calc4096四方のpngのバイト列() -> Result<Vec<u8>, 実行の失敗> {
    let 元の画像 = RgbaImage::from_fn(大きい一辺, 大きい一辺, |横, 縦| Rgba([横.to_le_bytes()[0], 縦.to_le_bytes()[0], (横 ^ 縦).to_le_bytes()[0], 255]));
    let mut バイト列 = Vec::new();
    元の画像.write_to(&mut Cursor::new(&mut バイト列), ImageFormat::Png)?;
    Ok(バイト列)
}

// 頭(IHDR)だけが 20000四方を名乗り、画素のデータを持たない PNG。断らずに復号すると約 1.6 GB を確保する大きさである。
fn calc頭だけ20000四方のpngのバイト列() -> Result<Vec<u8>, 実行の失敗> {
    let mut バイト列 = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut 頭 = Vec::new();
    頭.extend_from_slice(&20_000_u32.to_be_bytes());
    頭.extend_from_slice(&20_000_u32.to_be_bytes());
    頭.extend_from_slice(&[8, 6, 0, 0, 0]);
    pngへ塊を足す(&mut バイト列, *b"IHDR", &頭)?;
    pngへ塊を足す(&mut バイト列, *b"IDAT", &[0x78, 0x9C, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01])?;
    pngへ塊を足す(&mut バイト列, *b"IEND", &[])?;
    Ok(バイト列)
}

// PNG の塊(長さ・種類・中身・種類と中身の CRC-32)を末尾へ足す。
fn pngへ塊を足す(バイト列: &mut Vec<u8>, 種類: [u8; 4], 中身: &[u8]) -> Result<(), 実行の失敗> {
    バイト列.extend_from_slice(&u32::try_from(中身.len())?.to_be_bytes());
    let 始め = バイト列.len();
    バイト列.extend_from_slice(&種類);
    バイト列.extend_from_slice(中身);
    let 検査値 = calc_pngの検査値(&バイト列[始め..]);
    バイト列.extend_from_slice(&検査値.to_be_bytes());
    Ok(())
}

fn calc_pngの検査値(バイト列: &[u8]) -> u32 {
    let mut 値 = u32::MAX;
    for バイト in バイト列 {
        値 ^= u32::from(*バイト);
        for _ in 0..8 {
            値 = if 値 & 1 == 1 { (値 >> 1) ^ 0xEDB8_8320 } else { 値 >> 1 };
        }
    }
    !値
}

fn calc4096四方の寸法() -> 画像の寸法 {
    match 画像の寸法::default().try_with幅(大きい一辺).and_then(|寸法| 寸法.try_with高さ(大きい一辺)) {
        Ok(寸法) => 寸法,
        Err(理由) => panic!("4096四方は画像の寸法の上限に収まる: {理由}"),
    }
}

// 計算の時間を測る。計算の結果を落とす時間は入れない。
fn 時間を測る<結果>(計算: impl FnOnce() -> 結果) -> Duration {
    let 始め = Instant::now();
    let 結果 = std::hint::black_box(計算());
    let 時間 = 始め.elapsed();
    drop(結果);
    時間
}

fn calc中央値(時間list: &mut [Duration]) -> Duration {
    時間list.sort();
    時間list[時間list.len() / 2]
}

fn ミリ秒(時間: Duration) -> f64 {
    時間.as_secs_f64() * 1000.0
}
