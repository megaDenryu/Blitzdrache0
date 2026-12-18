//! @explain @purpose @external 植生の原型の glTF の JSON。詳細段の数だけメッシュを並べ、その並び順がそのまま詳細段番号順(先頭=最詳細)になる。
//! マテリアルを持たないためベースカラーはエンジン側の既定テクスチャ(白)が使われ、番兵背景色との差が最大になる。
//! 直方体1つぶんのbufferViewとaccessorとmeshの宣言は`sections`が作り、ここはglTF全体の骨組みだけを組む。

#[path = "植生の原型のgltfのjson/sections.rs"]
mod sections;

use super::geometry::直方体諸元;
use super::詳細段の中身の量::詳細段の中身の量;

pub(super) fn gltfを作る(諸元一覧: &[直方体諸元], バッファファイル名: &str, 量: 詳細段の中身の量) -> String {
    let バッファ長 = 量.バイト長() * 諸元一覧.len();
    let mut バッファビュー宣言一覧 = Vec::new();
    let mut アクセサ宣言一覧 = Vec::new();
    let mut メッシュ宣言一覧 = Vec::new();
    let mut ノード一覧 = Vec::new();
    let mut ノード番号一覧 = Vec::new();
    for (詳細段番号, 諸元) in 諸元一覧.iter().enumerate() {
        let 区間 = sections::詳細段の区間::from詳細段番号と諸元と量(詳細段番号, *諸元, 量);
        バッファビュー宣言一覧.push(区間.バッファビュー宣言);
        アクセサ宣言一覧.push(区間.アクセサ宣言);
        メッシュ宣言一覧.push(sections::メッシュ宣言を作る(詳細段番号));
        ノード一覧.push(format!("{{ \"mesh\": {詳細段番号} }}"));
        ノード番号一覧.push(詳細段番号.to_string());
    }
    format!(
        r#"{{
  "asset": {{ "version": "2.0" }},
  "buffers": [
    {{ "uri": "{バッファファイル名}", "byteLength": {バッファ長} }}
  ],
  "bufferViews": [
{}
  ],
  "accessors": [
{}
  ],
  "meshes": [
{}
  ],
  "nodes": [ {} ],
  "scenes": [ {{ "nodes": [{}] }} ],
  "scene": 0
}}
"#,
        バッファビュー宣言一覧.join(",\n"),
        アクセサ宣言一覧.join(",\n"),
        メッシュ宣言一覧.join(",\n"),
        ノード一覧.join(", "),
        ノード番号一覧.join(", ")
    )
}
