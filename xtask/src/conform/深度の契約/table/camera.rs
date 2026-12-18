//! @explain カメラの逆向き深度を持ち直す全接点。

use super::{カメラ深度, 接点};

pub(super) const 接点一覧: [接点; 11] = [
    接点 {
        契約: &カメラ深度,
        項目: "投影の近遠順",
        パス: "crates/blitz_math/src/frame/変換の生成.rs",
        期待する文字列: "Mat4::perspective_rh(縦視野角.値(), 縦横比, 遠クリップ.値(), 近クリップ.値())",
    },
    接点 {
        契約: &カメラ深度,
        項目: "平行投影の近遠順",
        パス: "crates/blitz_math/src/frame/変換の生成.rs",
        期待する文字列: "Mat4::orthographic_rh(-横半幅, 横半幅, -縦半幅, 縦半幅, 遠クリップ.値(), 近クリップ.値())",
    },
    接点 {
        契約: &カメラ深度,
        項目: "描画グラフの消去",
        パス: "crates/blitz_render/src/vulkan/graph/depth_attachment.rs",
        期待する文字列: "深度領域::カメラ => 0.0",
    },
    接点 {
        契約: &カメラ深度,
        項目: "CPU局所可視性の消去",
        パス: "crates/blitz_render/src/局所可視性補正/深度画像def.rs",
        期待する文字列: "pub const 深度の消去値: f32 = 0.0;",
    },
    接点 {
        契約: &カメラ深度,
        項目: "GPU局所可視性の消去",
        パス: "shaders/local_visibility_depth.slang",
        期待する文字列: "localVisibilityDepthClearValue = 0.0;",
    },
    接点 {
        契約: &カメラ深度,
        項目: "空中遠近の背景",
        パス: "shaders/aerial_composite.slang",
        期待する文字列: "if (depth <= 0.0)",
    },
    接点 {
        契約: &カメラ深度,
        項目: "空の遠面",
        パス: "shaders/sky_frame.slang",
        期待する文字列: "output.position = float4(ndc, 0.0, 1.0);",
    },
    接点 {
        契約: &カメラ深度,
        項目: "空中遠近の視錐台の端点",
        パス: "crates/blitz_appearance/src/時刻と天空と大気/視錐台の向きと最遠距離def.rs",
        期待する文字列: "const 遠面の深度: f32 = 0.0; const 近面の深度: f32 = 1.0;",
    },
    接点 {
        契約: &カメラ深度,
        項目: "空代表画素の視線の遠平面",
        パス: "crates/blitz_app/src/reports/空の代表画素/画素の視線.rs",
        期待する文字列: "const 遠面の深度: f64 = 0.0;",
    },
    接点 {
        契約: &カメラ深度,
        項目: "多段影のカメラ近平面",
        パス: "crates/blitz_render/src/cascade/camera_frustum.rs",
        期待する文字列: "let 近平面の隅list = 平面(1.0);",
    },
    接点 {
        契約: &カメラ深度,
        項目: "多段影のカメラ遠平面",
        パス: "crates/blitz_render/src/cascade/camera_frustum.rs",
        期待する文字列: "let 遠平面の隅list = 平面(0.0);",
    },
];
