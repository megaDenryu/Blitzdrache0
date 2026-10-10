//! 遠方環境から導く3つの派生表現の数学。拡散照度の立方体画像・鏡面畳込みの立方体画像・反射率積分表を、
//! 決定的な標本列で焼き上げる正本がここにある。Vulkanの資源も描画の順序も知らない純粋な計算だけである。
//!
//! CPU側に正本を置くのは、定数の環境を入れたときの解析解(拡散は円周率×放射輝度、鏡面はどの粗さ段も放射輝度そのもの)や
//! 標本数を上げたときの収束といった性質を、GPUを起動せずに検査できるようにするためである。
//! コンピュートシェーダーはこの式の写しであり、写しが正本からずれる欠陥は読み戻し検査だけが捉えられる。
//!
//! 内側は3層に分かれる。量と品質の選択(一辺・粗さ・段・3つの解像度・遠方環境の内容)、標本の道具
//! (ハンマーズリー列・接基底・GGXの半ベクトル・立方体テクセルの参照)、焼き上げ(拡散照度・鏡面畳込み・反射率積分表)であり、
//! 依存はこの並びの向きにだけ流れる。
//! 参照: `_doc/設計/放射輝度問い合わせ階層.md`「派生表現(3-Ib)」

#[path = "derived/brdf_axis.rs"]
mod brdf_axis;
#[path = "derived/brdf_integration.rs"]
mod brdf_integration;
#[path = "derived/brdf_resolution.rs"]
mod brdf_resolution;
#[path = "derived/確認用の遠方環境.rs"]
mod 確認用の遠方環境;
#[path = "derived/cube_side.rs"]
mod cube_side;
#[path = "derived/立方体テクセルの参照.rs"]
mod 立方体テクセルの参照;
#[path = "derived/拡散照度.rs"]
mod 拡散照度;
#[path = "derived/拡散照度の解像度def.rs"]
mod 拡散照度の解像度def;
#[path = "derived/遠方環境の内容def.rs"]
mod 遠方環境の内容def;
#[path = "derived/error.rs"]
mod error;
#[path = "derived/ggxの半ベクトルの標本.rs"]
mod ggxの半ベクトルの標本;
#[path = "derived/hammersley.rs"]
mod hammersley;
#[path = "derived/粗さ段def.rs"]
mod 粗さ段def;
#[path = "derived/roughness.rs"]
mod roughness;
#[path = "derived/鏡面畳込み.rs"]
mod 鏡面畳込み;
#[path = "derived/鏡面畳込みの解像度def.rs"]
mod 鏡面畳込みの解像度def;
#[path = "derived/接空間の向き.rs"]
mod 接空間の向き;
#[path = "derived/接基底.rs"]
mod 接基底;

#[cfg(test)]
#[path = "derived/派生表現tests.rs"]
mod 派生表現tests;

pub use brdf_axis::{calc法線と視線の余弦, try_calc粗さ};
pub use brdf_integration::{try_反射率積分表のテクセル値, try_反射率積分表を焼く, 反射率積分表の標本数, 積分する};
pub use brdf_resolution::反射率積分表の解像度;
pub use 確認用の遠方環境::{try_定数の遠方環境, try_方向性の強い遠方環境};
pub use cube_side::立方体画像の一辺;
pub use 立方体テクセルの参照::{calc向きから立方体テクセル, 立方体テクセルの通し番号};
pub use 拡散照度::{拡散照度のテクセル値, 拡散照度の標本数, 拡散照度を焼く};
pub use 拡散照度の解像度def::拡散照度の解像度;
pub use 遠方環境の内容def::遠方環境の内容;
pub use error::派生表現Error;
pub use hammersley::calcハンマーズリー標本;
pub use 粗さ段def::粗さ段;
pub use roughness::粗さ;
pub use 鏡面畳込み::{鏡面畳込みのテクセル値, 鏡面畳込みの標本数, 鏡面畳込みの段を焼く};
pub use 鏡面畳込みの解像度def::鏡面畳込みの解像度;
pub use 接基底::{接基底の向きを戻す, 接基底を組む};
