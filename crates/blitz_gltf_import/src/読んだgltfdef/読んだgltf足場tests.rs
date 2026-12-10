//! 足場テスト: glTF のバイト列からプレハブのコマンドを組み、当てて取り消して保存して開き直す通しと、画像・頂点・ノードの上限の断りを確かめる。確かめ終えたら消す。
#![allow(clippy::unwrap_used)]

use base64::Engine;
use blitz_editor_core::{保存できるファイル, 編集できるファイル};
use blitz_math::メートル;
use blitz_model_editing_core::{
    取り込んだメッシュの生成Error, 単独の操作, 当て先の選び方, 形Command, 形の識別子, 操作の層の中身, 操作の層の添字, 画像の復号Error, 層の状態, 面の角のUV, 面取りの設定,
};
use blitz_prefab_editing_core::{アセットの識別子, ゲームオブジェクトの識別子, プレハブ, プレハブCommand, プレハブの書き換え, 兄弟の中の添字, 持ち込む先, 木Command};

use crate::{取り込みのコマンドの生成Error, 取り込みの結果, 取り込みの知らせ, 外部の参照の中身Map, 捨てた頂点の属性Kind, 読んだglTF};

const 赤い点の画像: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

// 天板(継ぎ目で UV が違う4+2頂点・法線・画像つきの材質)と、同じメッシュを使う2本の脚と、鏡に写した(x の大きさが負の)脚1本を持つ机。
const 机の記述: &str = r#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],
"nodes":[{"name":"机","children":[1,2,3,4]},{"name":"天板","mesh":0},{"name":"脚A","mesh":1,"translation":[0.1,0,0]},{"name":"脚B","mesh":1,"translation":[0.9,0,0]},{"name":"脚C","mesh":1,"translation":[0.5,0,0],"scale":[-1,1,1]}],
"meshes":[{"name":"天板","primitives":[{"attributes":{"POSITION":0,"NORMAL":1,"TEXCOORD_0":2},"indices":3,"material":0}]},{"name":"脚","primitives":[{"attributes":{"POSITION":4},"indices":5}]}],
"materials":[{"name":"木","pbrMetallicRoughness":{"baseColorTexture":{"index":0},"metallicFactor":0.0,"roughnessFactor":0.5}}],
"textures":[{"source":0}],"images":[{"uri":"data:image/png;base64,__PNG__"}],
"buffers":[{"byteLength":452}],
"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":144},{"buffer":0,"byteOffset":144,"byteLength":144},{"buffer":0,"byteOffset":288,"byteLength":96},{"buffer":0,"byteOffset":384,"byteLength":24},{"buffer":0,"byteOffset":408,"byteLength":36},{"buffer":0,"byteOffset":444,"byteLength":6}],
"accessors":[{"bufferView":0,"componentType":5126,"count":12,"type":"VEC3","min":[0,0,0],"max":[1,1,1]},{"bufferView":1,"componentType":5126,"count":12,"type":"VEC3"},{"bufferView":2,"componentType":5126,"count":12,"type":"VEC2"},{"bufferView":3,"componentType":5123,"count":12,"type":"SCALAR"},{"bufferView":4,"componentType":5126,"count":3,"type":"VEC3","min":[1,0,0],"max":[1,1,1]},{"bufferView":5,"componentType":5123,"count":3,"type":"SCALAR"}]}"#;

fn 四の倍数にそろえる(mut バイト列: Vec<u8>, 詰める値: u8) -> Vec<u8> {
    while !バイト列.len().is_multiple_of(4) {
        バイト列.push(詰める値);
    }
    バイト列
}

fn glbにする(json: &str, bin: &[u8]) -> Vec<u8> {
    let json = 四の倍数にそろえる(json.as_bytes().to_vec(), b' ');
    let bin = 四の倍数にそろえる(bin.to_vec(), 0);
    let 全体の長さ = u32::try_from(12 + 8 + json.len() + 8 + bin.len()).unwrap();
    let mut 出力 = b"glTF".to_vec();
    出力.extend_from_slice(&2u32.to_le_bytes());
    出力.extend_from_slice(&全体の長さ.to_le_bytes());
    for (種類, 中身) in [(0x4E4F_534Au32, &json), (0x004E_4942u32, &bin)] {
        出力.extend_from_slice(&u32::try_from(中身.len()).unwrap().to_le_bytes());
        出力.extend_from_slice(&種類.to_le_bytes());
        出力.extend_from_slice(中身);
    }
    出力
}

fn f32列(値list: &[f32]) -> Vec<u8> {
    値list.iter().flat_map(|値| 値.to_le_bytes()).collect()
}

fn u16列(値list: &[u16]) -> Vec<u8> {
    値list.iter().flat_map(|値| 値.to_le_bytes()).collect()
}

fn 机のglb() -> Vec<u8> {
    // 四面体の天板。面ごとに頂点を分けて書く(継ぎ目をまとめないと、どの辺も面が1つだけの辺になり、面取りが当たらない)。
    let (頂点a, 頂点b, 頂点c, 頂点d) = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
    let 天板の位置: Vec<f32> = [頂点a, 頂点b, 頂点c, 頂点a, 頂点d, 頂点b, 頂点a, 頂点c, 頂点d, 頂点b, 頂点d, 頂点c].concat();
    let 法線 = [0.0, -1.0, 0.0].repeat(12);
    let uv = [0.0, 0.25, 1.0, 0.0, 0.0, 1.0].repeat(4);
    let 脚の位置 = [1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0];
    let bin = [f32列(&天板の位置), f32列(&法線), f32列(&uv), u16列(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]), f32列(&脚の位置), u16列(&[0, 1, 2]), vec![0, 0]].concat();
    glbにする(&机の記述.replace("__PNG__", 赤い点の画像), &bin)
}

fn 空のプレハブ() -> プレハブ {
    プレハブ::from箱だけの形を持つゲームオブジェクト(アセットの識別子::from乱数())
}

fn 識別子(番号: u32) -> ゲームオブジェクトの識別子 {
    ゲームオブジェクトの識別子::from番号(番号)
}

fn 取り込む先() -> 持ち込む先 {
    持ち込む先::from親と位置(ゲームオブジェクトの識別子::根, 兄弟の中の添字::from添字(1))
}

fn 組む(glb: &[u8], プレハブ: &プレハブ) -> Result<取り込みの結果, 取り込みのコマンドの生成Error> {
    let 読んだ = 読んだglTF::try_parse(glb).unwrap();
    assert!(読んだ.try_外部の参照list().unwrap().is_empty());
    読んだ.try_コマンドを組む(&外部の参照の中身Map::default(), プレハブ, 取り込む先(), "机の取り込み")
}

fn 当てる(前: &プレハブ, コマンド: &プレハブCommand) -> (プレハブ, プレハブの書き換え) {
    let 確かめた = 前.checkコマンド(コマンド).unwrap();
    let (後, 材料, _) = 前.clone().apply確かめた適用(確かめた).分解する();
    (後, 材料)
}

fn 子の番号list(プレハブ: &プレハブ, 親: u32) -> Vec<u32> {
    プレハブ.木().find子list(識別子(親)).unwrap().iter().map(|子| 子.番号()).collect()
}

fn 共有の数(プレハブ: &プレハブ, 形: u32) -> usize {
    プレハブ.木().calc形ごとの共有の数map().find(形の識別子::from番号(形)).unwrap().数()
}

fn x座標がすべて(プレハブ: &プレハブ, 形: u32, 期待: f32) -> bool {
    let 形 = プレハブ.find映している形(形の識別子::from番号(形)).unwrap();
    形.計算したメッシュ().頂点list().iter().all(|頂点| 頂点.位置().x().値() == 期待)
}

fn 面取り() -> 操作の層の中身 {
    操作の層の中身::単独の操作(単独の操作::面取りする { 設定: 面取りの設定::try_from幅と分割数(メートル::new(0.05), 1).unwrap(), 当て先: 当て先の選び方::全部 })
}

#[test]
fn 机を組んで当てると木と形と材質と画像が入り取り消しで戻る() {
    let 前 = 空のプレハブ();
    let 結果 = 組む(&机のglb(), &前).unwrap();
    assert!(結果.知らせlist().contains(&取り込みの知らせ::頂点をまとめた { 数: 8 }));
    assert!(結果.知らせlist().contains(&取り込みの知らせ::頂点の属性を捨てた(捨てた頂点の属性Kind::法線)));
    assert_eq!(結果.根(), 識別子(2));
    let (後, 材料) = 当てる(&前, 結果.コマンド());
    assert_eq!(子の番号list(&後, 0), vec![1, 2]);
    assert_eq!(子の番号list(&後, 2), vec![3]);
    assert_eq!(子の番号list(&後, 3), vec![4, 5, 6, 7]);
    assert_eq!(後.形map().iter().count(), 4);
    assert_eq!((共有の数(&後, 1), 共有の数(&後, 2), 共有の数(&後, 3)), (1, 2, 1));
    assert_eq!(後.モデル全体の値().名前付きの画像map().画像の数(), 1);
    assert_eq!(後.モデル全体の値().材質map().iter材質().count(), 1);
    let 天板 = 後.find映している形(形の識別子::from番号(1)).unwrap();
    assert_eq!((天板.計算したメッシュ().頂点list().len(), 天板.計算したメッシュ().面list().len(), 天板.積み重ね().操作の層list().len()), (4, 4, 2));
    let uvlist = 天板.計算したメッシュ().属性map().共有しているuvlist().unwrap();
    assert!(matches!(uvlist.uvlist()[0], 面の角のUV::置いた(位置) if 位置.v() == 0.75));
    assert!(x座標がすべて(&後, 2, 1.0) && x座標がすべて(&後, 3, -1.0));
    let (戻した後, _) = 後.clone().apply取り消しの材料(材料).分解する();
    assert_eq!((戻した後.木().ノードの数(), 戻した後.形map().iter().count()), (前.木().ノードの数(), 前.形map().iter().count()));
    assert_eq!((戻した後.モデル全体の値().名前付きの画像map().画像の数(), 戻した後.モデル全体の値().材質map().iter材質().count()), (0, 0));
    let (やり直した後, _) = 当てる(&戻した後, 結果.コマンド());
    assert_eq!(やり直した後, 後);
}

#[test]
fn 取り込んだ天板に面取りを積み脚を切り離し保存して開き直す() {
    let 前 = 空のプレハブ();
    let (後, _) = 当てる(&前, 組む(&机のglb(), &前).unwrap().コマンド());
    let 層 = 後.find映している形(形の識別子::from番号(1)).unwrap().次に足す層の識別子();
    let 面取りする = プレハブCommand::形 { 形: 形の識別子::from番号(1), コマンド: 形Command::層を足す { 添字: 操作の層の添字::from添字(2), 層, 中身: 面取り() } };
    let (面取り後, _) = 当てる(&後, &面取りする);
    let 面取りした形 = 面取り後.find映している形(形の識別子::from番号(1)).unwrap();
    assert_eq!(面取りした形.一番上の層の計算の結果().状態(), 層の状態::当てた);
    assert!(面取りした形.計算したメッシュ().面list().len() > 4, "状態 {:?}", 面取りした形.一番上の層の計算の結果().状態());
    let 切り離す = プレハブCommand::木(木Command::形をこのゲームオブジェクトだけのものにする { ゲームオブジェクト: 識別子(6), 新しい形の識別子: 面取り後.形map().次に発行する識別子() });
    let (切り離した後, _) = 当てる(&面取り後, &切り離す);
    assert_eq!((共有の数(&切り離した後, 2), 共有の数(&切り離した後, 4)), (1, 1));
    let 開き直した = プレハブ::try_from保存の内容(&切り離した後.to保存の内容()).unwrap();
    assert_eq!(開き直した, 切り離した後);
}

#[test]
fn 空の根の名前は代わりの名前に直して知らせる() {
    let 読んだ = 読んだglTF::try_parse(&机のglb()).unwrap();
    let 結果 = 読んだ.try_コマンドを組む(&外部の参照の中身Map::default(), &空のプレハブ(), 取り込む先(), "").unwrap();
    assert!(結果.知らせlist().iter().any(|知らせ| matches!(知らせ, 取り込みの知らせ::名前を直した { .. })));
}

fn 画像だけのglb(使う画像の数: usize, uri: &str) -> Vec<u8> {
    let 画像list = vec![format!(r#"{{"uri":"{uri}"}}"#); 使う画像の数].join(",");
    let 材質list = (0..使う画像の数).map(|番号| format!(r#"{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":{番号}}}}}}}"#)).collect::<Vec<_>>().join(",");
    let 画像のテクスチャlist = (0..使う画像の数).map(|番号| format!(r#"{{"source":{番号}}}"#)).collect::<Vec<_>>().join(",");
    let primitive_list = (0..使う画像の数).map(|番号| format!(r#"{{"attributes":{{"POSITION":0}},"indices":1,"material":{番号}}}"#)).collect::<Vec<_>>().join(",");
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],"meshes":[{{"primitives":[{primitive_list}]}}],"materials":[{材質list}],"textures":[{画像のテクスチャlist}],"images":[{画像list}],"buffers":[{{"byteLength":48}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":40,"byteLength":6}}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[0,1,1]}},{{"bufferView":1,"componentType":5123,"count":3,"type":"SCALAR"}}]}}"#
    );
    let bin = [f32列(&[0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]), vec![0; 4], u16列(&[0, 1, 2]), vec![0; 2]].concat();
    glbにする(&json, &bin)
}

fn data_uri(バイト列: &[u8]) -> String {
    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(バイト列))
}

fn crc32(バイト列: &[u8]) -> u32 {
    let mut 値 = u32::MAX;
    for バイト in バイト列 {
        値 ^= u32::from(*バイト);
        for _ in 0..8 {
            値 = if 値 & 1 == 1 { (値 >> 1) ^ 0xEDB8_8320 } else { 値 >> 1 };
        }
    }
    !値
}

fn pngの塊(種類: &[u8; 4], 中身: &[u8]) -> Vec<u8> {
    let 検査対象 = [種類.as_slice(), 中身].concat();
    [u32::try_from(中身.len()).unwrap().to_be_bytes().to_vec(), 検査対象.clone(), crc32(&検査対象).to_be_bytes().to_vec()].concat()
}

// ヘッダの幅だけが大きい PNG(画素は復号しない)。
fn 幅が広いpng(幅: u32) -> Vec<u8> {
    let ihdr = [幅.to_be_bytes().to_vec(), 1u32.to_be_bytes().to_vec(), vec![8, 6, 0, 0, 0]].concat();
    [vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A], pngの塊(b"IHDR", &ihdr), pngの塊(b"IDAT", &[0])].concat()
}

#[test]
fn 画像が17枚なら復号せずに断る() {
    let 断られた = 組む(&画像だけのglb(17, &data_uri(&幅が広いpng(5000))), &空のプレハブ()).unwrap_err();
    assert_eq!(断られた, 取り込みのコマンドの生成Error::画像が多すぎる { 今の数: 0, 足す数: 17, 上限: 16 });
}

#[test]
fn pngでもjpegでもない画像と辺が4096を超える画像は断る() {
    let 断られた = 組む(&画像だけのglb(1, "data:image/png;base64,aGVsbG8="), &空のプレハブ()).unwrap_err();
    assert!(matches!(断られた, 取り込みのコマンドの生成Error::画像を復号できない { 理由: 画像の復号Error::PNGでもJPEGでもない, .. }), "{断られた}");
    let 広い = 組む(&画像だけのglb(1, &data_uri(&幅が広いpng(5000))), &空のプレハブ()).unwrap_err();
    assert!(matches!(広い, 取り込みのコマンドの生成Error::画像を復号できない { 理由: 画像の復号Error::寸法が範囲の外(_), .. }), "{広い}");
}

// 位置がどれも違う三角形を、行と列の格子の上に並べたメッシュ(頂点は 1,000,500 個で、上限の 1,000,000 を超える)の glb。
fn 頂点が多すぎるglb() -> Vec<u8> {
    let mut 位置list: Vec<f32> = Vec::new();
    for 行 in 0..667u16 {
        for 列 in 0..500u16 {
            let (x, z) = (f32::from(列 * 4), f32::from(行 * 4));
            位置list.extend_from_slice(&[x, 0.0, z, x + 1.0, 1.0, z, x + 2.0, 0.0, z + 1.0]);
        }
    }
    let 頂点の数: u32 = 1_000_500;
    let 索引list: Vec<u8> = (0..頂点の数).flat_map(u32::to_le_bytes).collect();
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}},"indices":1}}]}}],"buffers":[{{"byteLength":16008000}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":12006000}},{{"buffer":0,"byteOffset":12006000,"byteLength":4002000}}],"accessors":[{{"bufferView":0,"componentType":5126,"count":{頂点の数},"type":"VEC3","min":[0,0,0],"max":[1998,1,2665]}},{{"bufferView":1,"componentType":5125,"count":{頂点の数},"type":"SCALAR"}}]}}"#
    );
    glbにする(&json, &[f32列(&位置list), 索引list].concat())
}

#[test]
fn 頂点の数が上限を超えるメッシュは断る() {
    let 断られた = 組む(&頂点が多すぎるglb(), &空のプレハブ()).unwrap_err();
    assert!(matches!(断られた, 取り込みのコマンドの生成Error::取り込んだメッシュを作れない { 理由: 取り込んだメッシュの生成Error::頂点が多すぎる { .. }, .. }), "{断られた}");
}

#[test]
fn ノードの数が上限を超えるとプレハブの確認が断る() {
    let 子の番号list: Vec<String> = (1..=65_540).map(|番号| 番号.to_string()).collect();
    let 空のノードlist = vec!["{}"; 65_540].join(",");
    let json = format!(r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"children":[{}]}},{空のノードlist}]}}"#, 子の番号list.join(","));
    let 断られた = 組む(json.as_bytes(), &空のプレハブ()).unwrap_err();
    assert!(matches!(断られた, 取り込みのコマンドの生成Error::プレハブの確認(_)), "{断られた}");
}
