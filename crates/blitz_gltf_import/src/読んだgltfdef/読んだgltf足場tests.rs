// 足場テスト: 読んだglTF と中間の形の作りを、テストの中で組んだ glTF のバイト列で確かめる。確かめ終えたら消す。
#![allow(clippy::unwrap_used)]

use base64::{engine::general_purpose::STANDARD, Engine};

use crate::{外部の参照の中身Map, 取り込みの知らせ, 取り込んだ中間の形, 読んだglTF, シーンの取り込みError};

type 行列 = [[f32; 4]; 4];

fn バイト列に足す(出力: &mut Vec<u8>, 位置list: &[[f32; 3]], 索引list: &[u16], uvlist: Option<&[[f32; 2]]>) -> [usize; 3] {
    let 位置の始め = 出力.len();
    位置list.iter().flatten().for_each(|成分| 出力.extend(成分.to_le_bytes()));
    let 索引の始め = 出力.len();
    索引list.iter().for_each(|索引| 出力.extend(索引.to_le_bytes()));
    while 出力.len() % 4 != 0 {
        出力.push(0);
    }
    let uvの始め = 出力.len();
    uvlist.into_iter().flatten().flatten().for_each(|成分| 出力.extend(成分.to_le_bytes()));
    [位置の始め, 索引の始め, uvの始め]
}

fn 最小と最大(位置list: &[[f32; 3]]) -> (String, String) {
    let 軸ごと = |関数: fn(f32, f32) -> f32, 初期: f32| [0, 1, 2].map(|軸| 位置list.iter().map(|位置| 位置[軸]).fold(初期, 関数));
    (format!("{:?}", 軸ごと(f32::min, f32::MAX)), format!("{:?}", 軸ごと(f32::max, f32::MIN)))
}

// 位置・索引・UV を1つの buffer に入れた glTF の JSON。残りの JSON は、materials・meshes・nodes・scenes などを、コンマ区切りの JSON のメンバーで書く。
fn 文書(位置list: &[[f32; 3]], 索引list: &[u16], uvlist: Option<&[[f32; 2]]>, 残りのjson: &str) -> String {
    let mut バイト列 = Vec::new();
    let [位置の始め, 索引の始め, uvの始め] = バイト列に足す(&mut バイト列, 位置list, 索引list, uvlist);
    let (最小, 最大) = 最小と最大(位置list);
    let uvのjson = uvlist.map_or(String::new(), |_| format!(r#",{{"buffer":0,"byteOffset":{uvの始め},"byteLength":{}}}"#, バイト列.len() - uvの始め));
    let uvのaccessor = uvlist.map_or(String::new(), |_| format!(r#",{{"bufferView":2,"componentType":5126,"count":{},"type":"VEC2"}}"#, 位置list.len()));
    format!(
        r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":{長さ},"uri":"data:application/octet-stream;base64,{符号}"}}],
"bufferViews":[{{"buffer":0,"byteOffset":{位置の始め},"byteLength":{位置の長さ}}},{{"buffer":0,"byteOffset":{索引の始め},"byteLength":{索引の長さ}}}{uvのjson}],
"accessors":[{{"bufferView":0,"componentType":5126,"count":{頂点数},"type":"VEC3","min":{最小},"max":{最大}}},{{"bufferView":1,"componentType":5123,"count":{索引数},"type":"SCALAR"}}{uvのaccessor}],{残りのjson}}}"#,
        長さ = バイト列.len(),
        符号 = STANDARD.encode(&バイト列),
        位置の長さ = 索引の始め - 位置の始め,
        索引の長さ = 索引list.len() * 2,
        頂点数 = 位置list.len(),
        索引数 = 索引list.len(),
    )
}

fn 取り込む(文字列: &str) -> Result<取り込んだ中間の形, シーンの取り込みError> {
    読んだglTF::try_parse(文字列.as_bytes())?.try_to中間の形(&外部の参照の中身Map::default())
}

const 四角形の位置: [[f32; 3]; 6] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 0.0]];
const 四角形のUV: [[f32; 2]; 6] = [[0.0, 0.0], [1.0, 0.0], [1.0, 0.25], [0.0, 0.25], [0.5, 0.5], [0.75, 0.75]];

fn 四角形の文書(残りのjson: &str) -> String {
    文書(&四角形の位置, &[0, 1, 2, 4, 2, 3], Some(&四角形のUV), 残りのjson)
}

const 一つのメッシュ: &str = r#""meshes":[{"primitives":[{"attributes":{"POSITION":0,"TEXCOORD_0":2},"indices":1}]}]"#;

#[test]
fn 継ぎ目の頂点がまとまりUVが面の角に残りvが反転する() {
    let 中間 = 取り込む(&四角形の文書(&format!(r#"{一つのメッシュ},"nodes":[{{"mesh":0}}],"scenes":[{{"nodes":[0]}}]"#))).unwrap();
    let 形 = &中間.形list()[0];
    assert_eq!(形.頂点の位置list().len(), 4);
    assert_eq!(形.面list().len(), 2);
    let uv = 形.角のuvlist().unwrap();
    assert_eq!(uv.len(), 6);
    assert!(中間.知らせlist().contains(&取り込みの知らせ::頂点をまとめた { 数: 2 }));
    assert_eq!(中間.ノードlist()[0].形().map(|番号| 番号.添字()), Some(0));
}

fn 行列の積(左: 行列, 右: 行列) -> 行列 {
    [0, 1, 2, 3].map(|列| [0, 1, 2, 3].map(|行| (0..4).map(|添字| 左[添字][行] * 右[列][添字]).sum()))
}

fn 点を写す(行列: 行列, 点: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|行| 行列[0][行] * 点[0] + 行列[1][行] * 点[1] + 行列[2][行] * 点[2] + 行列[3][行])
}

fn 近いか(a: [f32; 3], b: [f32; 3]) -> bool {
    (0..3).all(|軸| (a[軸] - b[軸]).abs() < 1.0e-4)
}

// 鏡に写した親の下の子と孫で、元の変換の積で写した点と、直した変換の積で鏡写しの形の点を写した点が一致する。
#[test]
fn 鏡に写した親の下でも見た目が変わらない() {
    let ノード = r#""nodes":[{"scale":[-1,1,1],"translation":[1,2,3],"children":[1]},{"translation":[0.5,-1,2],"rotation":[0,0.7071068,0,0.7071068],"children":[2]},{"scale":[1,2,1],"translation":[-3,1,0.25],"mesh":0}]"#;
    let 全体 = 四角形の文書(&format!(r#"{一つのメッシュ},{ノード},"scenes":[{{"nodes":[0]}}]"#));
    let 中間 = 取り込む(&全体).unwrap();
    let gltf = gltf::Gltf::from_slice(全体.as_bytes()).unwrap();
    let 元の積 = gltf.nodes().take(3).map(|ノード| ノード.transform().matrix()).reduce(行列の積).unwrap();
    let 直した積 = 中間.ノードlist().iter().map(|ノード| ノード.ローカル変換().to変換().gpu境界用の列優先配列()).reduce(行列の積).unwrap();
    let 形 = &中間.形list()[0];
    assert_eq!(中間.形list().len(), 1);
    for (元の位置, 形の位置) in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]].iter().zip(形.頂点の位置list()) {
        let 元 = 点を写す(元の積, *元の位置);
        let 新 = 点を写す(直した積, 形の位置.境界用xyz配列());
        assert!(近いか(元, 新), "{元:?} と {新:?}");
    }
}

#[test]
fn 同じメッシュを使うノードは形を共有し鏡写しは別の形になる() {
    let ノード = r#""nodes":[{"mesh":0},{"mesh":0,"translation":[1,0,0]},{"mesh":0,"scale":[-1,1,1]}]"#;
    let 中間 = 取り込む(&四角形の文書(&format!(r#"{一つのメッシュ},{ノード},"scenes":[{{"nodes":[0,1,2]}}]"#))).unwrap();
    let 番号list: Vec<Option<usize>> = 中間.ノードlist().iter().map(|ノード| ノード.形().map(|番号| 番号.添字())).collect();
    assert_eq!(番号list, vec![Some(0), Some(0), Some(1)]);
    assert_eq!(中間.形list()[1].名前().文字列(), "メッシュ0(鏡写し)");
}

#[test]
fn 大きさ0と2回たどるノードと必須の拡張とシーンの無いファイルを断る() {
    let 断る = |残り: &str| 取り込む(&四角形の文書(残り)).unwrap_err().to_string();
    assert!(断る(&format!(r#"{一つのメッシュ},"nodes":[{{"mesh":0,"scale":[0,1,1]}}],"scenes":[{{"nodes":[0]}}]"#)).contains("大きさが0"));
    assert!(断る(&format!(r#"{一つのメッシュ},"nodes":[{{"children":[1,1]}},{{}}],"scenes":[{{"nodes":[0]}}]"#)).contains("2回たどった"));
    assert!(断る(r#""nodes":[{}],"scenes":[{"nodes":[0]}],"extensionsRequired":["KHR_draco_mesh_compression"],"extensionsUsed":["KHR_draco_mesh_compression"]"#).contains("KHR_draco"));
    assert!(断る(r#""nodes":[{}]"#).contains("シーンが無い"));
}

#[test]
fn 帯と扇と線のプリミティブを三角形にし線は捨てる() {
    let メッシュ = r#""meshes":[{"primitives":[{"attributes":{"POSITION":0},"mode":5},{"attributes":{"POSITION":0},"mode":6},{"attributes":{"POSITION":0},"mode":1}]}]"#;
    let 全体 = 文書(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]], &[0, 1, 2], None, &format!(r#"{メッシュ},"nodes":[{{"mesh":0}}],"scenes":[{{"nodes":[0]}}]"#));
    let 中間 = 取り込む(&全体).unwrap();
    assert_eq!(中間.形list()[0].面list().len(), 4);
    assert!(中間.知らせlist().contains(&取り込みの知らせ::点と線のプリミティブを捨てた { 数: 1 }));
}

#[test]
fn 外部の参照を挙げ中身の無い参照と外の場所を断る() {
    let 全体 = r#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":12,"uri":"a%20b.bin"}],"bufferViews":[{"buffer":0,"byteLength":12}],"accessors":[{"bufferView":0,"componentType":5126,"count":1,"type":"VEC3","min":[0,0,0],"max":[0,0,0]}],
"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"nodes":[{"mesh":0}],"scenes":[{"nodes":[0]}]}"#;
    let 読んだ = 読んだglTF::try_parse(全体.as_bytes()).unwrap();
    let 参照list = 読んだ.try_外部の参照list().unwrap();
    assert_eq!(参照list.len(), 1);
    assert_eq!(参照list[0].相対パスの表記(), "a b.bin");
    assert!(読んだ.try_to中間の形(&外部の参照の中身Map::default()).unwrap_err().to_string().contains("渡されていない"));
    assert!(読んだ.try_to中間の形(&外部の参照の中身Map::default().with参照の中身("a%20b.bin", vec![0; 8])).unwrap_err().to_string().contains("短い"));
    let 外 = 全体.replace("a%20b.bin", "https://example.com/a.bin");
    assert!(読んだglTF::try_parse(外.as_bytes()).unwrap().try_外部の参照list().is_err());
}

#[test]
fn 材質と画像と写せない欄の知らせと名前の直し() {
    let 材質 = r#""images":[{"uri":"data:image/png;base64,AAAA","name":"画像"}],"textures":[{"source":0}],"materials":[{"name":"木","pbrMetallicRoughness":{"baseColorTexture":{"index":0},"roughnessFactor":0.25},"normalTexture":{"index":0},"doubleSided":true}]"#;
    let メッシュ = r#""meshes":[{"name":"","primitives":[{"attributes":{"POSITION":0,"TEXCOORD_0":2},"indices":1,"material":0}]}]"#;
    let 中間 = 取り込む(&四角形の文書(&format!(r#"{材質},{メッシュ},"nodes":[{{"mesh":0}}],"scenes":[{{"nodes":[0]}}]"#))).unwrap();
    assert_eq!(中間.材質list().len(), 1);
    assert_eq!(中間.画像list()[0].符号化したバイト列(), &[0, 0, 0]);
    assert_eq!(中間.形list()[0].面の材質list().unwrap().len(), 2);
    let 文list: Vec<String> = 中間.知らせlist().iter().map(ToString::to_string).collect();
    assert!(文list.iter().any(|文| 文.contains("法線の画像")), "{文list:?}");
    assert!(文list.iter().any(|文| 文.contains("両面")), "{文list:?}");
    assert!(文list.iter().any(|文| 文.contains("名前の規則に合わせて")), "{文list:?}");
    assert_eq!(取り込む(&四角形の文書(&format!(r#"{材質},{メッシュ},"nodes":[{{"mesh":0}}],"scenes":[{{"nodes":[0]}}]"#))).unwrap(), 中間);
    let ビュー = 材質.replace(r#"{"uri":"data:image/png;base64,AAAA","name":"画像"}"#, r#"{"bufferView":1,"mimeType":"image/png"}"#);
    let 中間 = 取り込む(&四角形の文書(&format!(r#"{ビュー},{メッシュ},"nodes":[{{"mesh":0}}],"scenes":[{{"nodes":[0]}}]"#))).unwrap();
    assert_eq!(中間.画像list()[0].符号化したバイト列(), &[0, 0, 1, 0, 2, 0, 4, 0, 2, 0, 3, 0]);
}
