//! @explain @contract テスト材料のバッファ実体を組み立てる工程。返すのは三角形2枚ぶんのバイト列である。
//! プリミティブ1枚ぶんは位置36・法線36・UV24・インデックス6・4バイト境界への詰め物2の一覧であり、glTF の JSON のバッファビューがこの一覧へ手で一致している。

pub const プリミティブの長さ: usize = 104;

pub fn 二三角形のバイナリ() -> Vec<u8> {
    let mut バイト列 = Vec::new();
    三角形を積む(&mut バイト列, 0.0);
    三角形を積む(&mut バイト列, 2.0);
    バイト列
}

fn 三角形を積む(バイト列: &mut Vec<u8>, ずらし: f32) {
    for 値 in [ずらし, 0.0, 0.0, ずらし + 1.0, 0.0, 0.0, ずらし, 1.0, 0.0] {
        バイト列.extend_from_slice(&値.to_le_bytes());
    }
    for 値 in [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0] {
        バイト列.extend_from_slice(&値.to_le_bytes());
    }
    for 値 in [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0] {
        バイト列.extend_from_slice(&値.to_le_bytes());
    }
    for 値 in [0u16, 1, 2] {
        バイト列.extend_from_slice(&値.to_le_bytes());
    }
    バイト列.push(0);
    バイト列.push(0);
}
