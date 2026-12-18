//! @explain @contract 複数材質のテスト材料となるGLBを組み立てて書き出す工程。返すのは書き出したパスである。
//! Blenderの書き出しに頼らないのは、三角形の一覧順が実行ごとに変わりテスト材料として固定できないためである。
//! 生成物は実行環境の一時ディレクトリへ置く。作業ディレクトリの下へ書くと、`cargo test`の作業ディレクトリがクレート直下であるためリポジトリの中に生成物が残る。

#[path = "複数材質test準備/gltfのjson.rs"]
mod gltfのjson;
#[path = "複数材質test準備/バッファ実体.rs"]
mod バッファ実体;

use blitz_file::絶対ファイルパス;
use std::sync::atomic::{AtomicU64, Ordering};

const JSONチャンク種別: u32 = 0x4E4F_534A;
const BINチャンク種別: u32 = 0x004E_4942;

/// @purpose 書き出し先を呼び出しごとに分けるための通し番号。
static 通し番号: AtomicU64 = AtomicU64::new(0);

/// @purpose 注意: 書き出し先のファイル名へ通し番号を混ぜる。同じテスト材料を要求するテストが同じテストバイナリの中で並行して走るため、
/// 固定のファイル名にすると、片方が上書きしている最中にもう片方が読み、glTFの解析が途中のバイト列で失敗する。
pub(crate) fn write複数材質のglb(名前: &str) -> 絶対ファイルパス {
    let バイト列 = glbバイト列を組み立てる(&gltfのjson::calc_gltfのjson(), &バッファ実体::二三角形のバイナリ());
    let ディレクトリ = crate::テストツール::テストディレクトリtest準備::消さずに用意する("multi_material_fixture");
    let 番号 = 通し番号.fetch_add(1, Ordering::Relaxed);
    let ファイル = crate::テストツール::テストディレクトリtest準備::直下のファイル(&ディレクトリ, &format!("{名前}_{番号}.glb"));
    match ファイル.try_一時ファイル経由で書き込む(&バイト列) {
        Ok(()) => ファイル,
        Err(エラー) => panic!("テスト材料のGLBを書き出せなかった: {エラー}"),
    }
}

fn glbバイト列を組み立てる(gltfのjson: &str, バイナリ: &[u8]) -> Vec<u8> {
    let json部 = 境界へ揃える(gltfのjson.as_bytes(), b' ');
    let bin部 = 境界へ揃える(バイナリ, 0);
    let mut バイト列 = Vec::new();
    バイト列.extend_from_slice(b"glTF");
    バイト列.extend_from_slice(&2u32.to_le_bytes());
    バイト列.extend_from_slice(&to_u32の長さ(28 + json部.len() + bin部.len()).to_le_bytes());
    チャンクを足す(&mut バイト列, JSONチャンク種別, &json部);
    チャンクを足す(&mut バイト列, BINチャンク種別, &bin部);
    バイト列
}

fn チャンクを足す(出力: &mut Vec<u8>, 種別: u32, 中身: &[u8]) {
    出力.extend_from_slice(&to_u32の長さ(中身.len()).to_le_bytes());
    出力.extend_from_slice(&種別.to_le_bytes());
    出力.extend_from_slice(中身);
}

fn to_u32の長さ(長さ: usize) -> u32 {
    match u32::try_from(長さ) {
        Ok(値) => 値,
        Err(エラー) => panic!("テスト材料の長さがu32を超えた: {エラー}"),
    }
}

fn 境界へ揃える(中身: &[u8], 詰め物: u8) -> Vec<u8> {
    let mut 結果 = 中身.to_vec();
    while !結果.len().is_multiple_of(4) {
        結果.push(詰め物);
    }
    結果
}

/// @contract このglbは標準金属粗さPBRだけを宣言する。別の選択肢が出たら焼く側の破れであり、テストとして落とす。
pub(crate) fn 金属粗さpbrを取り出す(マテリアル: &blitz_engine::マテリアルデータ) -> &blitz_engine::金属粗さの物理ベース材質データ {
    match マテリアル {
        blitz_engine::マテリアルデータ::金属粗さPBR(値) => 値,
        blitz_engine::マテリアルデータ::地表の層の重ね合わせ(_) => panic!("焼いた材質が金属粗さPBRの選択肢でない"),
    }
}
