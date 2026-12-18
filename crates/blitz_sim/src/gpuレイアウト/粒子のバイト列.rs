//! @explain @contract 粒子のGPU表現(判断52・54): 1粒子32バイト(std430) = 位置vec4(w=逆質量) + 速度vec4(w=予備0.0)。
//! 布データは静止状態のみを保持するため、初期速度は常に0で埋める。粒子の位置と逆質量を生の単精度へ戻すのはこの1箇所である。

use crate::cloth::布データ;

const 粒子1件のバイト数: usize = 32;

impl 布データ {
    pub fn to粒子のバイト列(&self) -> Vec<u8> {
        let mut バイト列 = Vec::with_capacity(self.粒子一覧().len() * 粒子1件のバイト数);
        for 粒子 in self.粒子一覧() {
            let 位置 = 粒子.ワールド位置();
            バイト列.extend_from_slice(&位置.x().値().to_le_bytes());
            バイト列.extend_from_slice(&位置.y().値().to_le_bytes());
            バイト列.extend_from_slice(&位置.z().値().to_le_bytes());
            バイト列.extend_from_slice(&粒子.逆質量().値().to_le_bytes());
            バイト列.extend_from_slice(&0.0f32.to_le_bytes());
            バイト列.extend_from_slice(&0.0f32.to_le_bytes());
            バイト列.extend_from_slice(&0.0f32.to_le_bytes());
            バイト列.extend_from_slice(&0.0f32.to_le_bytes());
        }
        バイト列
    }
}
