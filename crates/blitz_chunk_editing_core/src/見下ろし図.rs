//! 見下ろし図の純粋な計算。下書きの等高線の一覧と粗マスの塗りの一覧を持ち、それらと正本(高さ場・地表材質の重み)の間の4つの計算を持つ。
//! 4つの計算は、等高線から高さ場を生成する・高さ場から等高線を導く・粗マスから地形を生成する・高さ場から粗マスを導くである。どれもブラウザ版(`editor_web/src/ツール/チャンク編集/編集モデル/`)と同じ結果にする。
//! あわせて、世界のファイルが持つチャンクごとの下書きと揃い(`世界の見下ろし図`)と、下書きを変えるか下書きと正本の間で生成するか導く見下ろし図Commandと、その確かめ・適用・取り消しの材料を持つ。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「見下ろし図の約束」、`_doc/設計/見下ろし図による地形編集.md`。

#[path = "見下ろし図/下書きと正本の揃いdef.rs"]
mod 下書きと正本の揃いdef;
#[path = "見下ろし図/下書きの変更の取り消しの材料def.rs"]
mod 下書きの変更の取り消しの材料def;
#[path = "見下ろし図/世界の見下ろし図def.rs"]
mod 世界の見下ろし図def;
#[path = "見下ろし図/倍精度の平面の位置def.rs"]
mod 倍精度の平面の位置def;
#[path = "見下ろし図/倍精度の高さと層の重みdef.rs"]
mod 倍精度の高さと層の重みdef;
#[path = "見下ろし図/折れ線への連結def.rs"]
mod 折れ線への連結def;
#[path = "見下ろし図/正本の生成の取り消しの材料def.rs"]
mod 正本の生成の取り消しの材料def;
#[path = "見下ろし図/確かめた下書きの変更def.rs"]
mod 確かめた下書きの変更def;
#[path = "見下ろし図/確かめた正本の生成def.rs"]
mod 確かめた正本の生成def;
#[path = "見下ろし図/確かめた見下ろし図のコマンドdef.rs"]
mod 確かめた見下ろし図のコマンドdef;
#[path = "見下ろし図/等値線の線分listdef.rs"]
mod 等値線の線分listdef;
#[path = "見下ろし図/等高線def.rs"]
mod 等高線def;
#[path = "見下ろし図/等高線から高さ場を生成できない理由def.rs"]
mod 等高線から高さ場を生成できない理由def;
#[path = "見下ろし図/等高線で固定した格子点def.rs"]
mod 等高線で固定した格子点def;
#[path = "見下ろし図/等高線の一覧def.rs"]
mod 等高線の一覧def;
#[path = "見下ろし図/等高線の番号def.rs"]
mod 等高線の番号def;
#[path = "見下ろし図/等高線の間隔def.rs"]
mod 等高線の間隔def;
#[path = "見下ろし図/粗マスから生成した地形def.rs"]
mod 粗マスから生成した地形def;
#[path = "見下ろし図/粗マスの一辺def.rs"]
mod 粗マスの一辺def;
#[path = "見下ろし図/粗マスの位置def.rs"]
mod 粗マスの位置def;
#[path = "見下ろし図/粗マスの分割def.rs"]
mod 粗マスの分割def;
#[path = "見下ろし図/粗マスの制御点listdef.rs"]
mod 粗マスの制御点listdef;
#[path = "見下ろし図/粗マスの塗りdef.rs"]
mod 粗マスの塗りdef;
#[path = "見下ろし図/粗マスの塗りの一覧def.rs"]
mod 粗マスの塗りの一覧def;
#[path = "見下ろし図/粗マスの計算の失敗def.rs"]
mod 粗マスの計算の失敗def;
#[path = "見下ろし図/見下ろし図commanddef.rs"]
mod 見下ろし図commanddef;
#[path = "見下ろし図/見下ろし図のコマンドの確認errordef.rs"]
mod 見下ろし図のコマンドの確認errordef;
#[path = "見下ろし図/見下ろし図の下書きdef.rs"]
mod 見下ろし図の下書きdef;
#[path = "見下ろし図/見下ろし図の取り消しの材料def.rs"]
mod 見下ろし図の取り消しの材料def;
#[path = "見下ろし図/連結した折れ線def.rs"]
mod 連結した折れ線def;

pub use 下書きと正本の揃いdef::下書きと正本の揃い;
pub use 下書きの変更の取り消しの材料def::下書きの変更の取り消しの材料;
pub use 世界の見下ろし図def::世界の見下ろし図;
pub use 正本の生成の取り消しの材料def::正本の生成の取り消しの材料;
pub use 確かめた下書きの変更def::確かめた下書きの変更;
pub use 確かめた正本の生成def::確かめた正本の生成;
pub use 確かめた見下ろし図のコマンドdef::確かめた見下ろし図のコマンド;
pub use 等高線def::{等高線, 等高線の形, 等高線の生成Error};
pub use 等高線から高さ場を生成できない理由def::等高線からの高さ場の生成Error;
pub use 等高線の一覧def::等高線List;
pub use 等高線の番号def::等高線の番号;
pub use 等高線の間隔def::{等高線の間隔, 等高線の間隔の生成Error};
pub use 粗マスから生成した地形def::粗マスから生成した地形;
pub use 粗マスの一辺def::{粗マスの一辺, 粗マスの一辺の生成Error};
pub use 粗マスの位置def::粗マスの位置;
pub use 粗マスの塗りdef::{粗マスの塗り, 粗マスの塗りの生成Error};
pub use 粗マスの塗りの一覧def::粗マスの塗りの一覧;
pub use 粗マスの計算の失敗def::粗マスの計算Error;
pub use 見下ろし図commanddef::見下ろし図Command;
pub use 見下ろし図のコマンドの確認errordef::見下ろし図のコマンドの確認Error;
pub use 見下ろし図の下書きdef::見下ろし図の下書き;
pub use 見下ろし図の取り消しの材料def::見下ろし図の取り消しの材料;
