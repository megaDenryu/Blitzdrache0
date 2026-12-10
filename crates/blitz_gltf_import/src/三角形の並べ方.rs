//! 三角形の並べ方: プリミティブの描画形式(Mode)と索引の列から、三角形の列を作る。

use gltf::mesh::Mode;

/// 描画形式が三角形の列を作るもの(TRIANGLES・TRIANGLE_STRIP・TRIANGLE_FAN)か。点と線の形式は取り込まない。
pub(crate) fn 三角形を作れる形式か(形式: Mode) -> bool {
    matches!(形式, Mode::Triangles | Mode::TriangleStrip | Mode::TriangleFan)
}

/// 索引の列を、形式の並べ方で三角形の列にする。TRIANGLE_STRIP では偶数番目の三角形の向きをそろえる。TRIANGLES の索引の数が3の倍数でなければ、None を返す。三角形でない形式は空の列にする。
pub(crate) fn 並べる(形式: Mode, 索引list: &[u32]) -> Option<Vec<[u32; 3]>> {
    match 形式 {
        Mode::Triangles => {
            if !索引list.len().is_multiple_of(3) {
                return None;
            }
            Some(索引list.chunks_exact(3).map(|三つ| [三つ[0], 三つ[1], 三つ[2]]).collect())
        }
        Mode::TriangleStrip => Some(
            索引list
                .windows(3)
                .enumerate()
                .map(|(順番, 三つ)| if 順番 % 2 == 0 { [三つ[0], 三つ[1], 三つ[2]] } else { [三つ[1], 三つ[0], 三つ[2]] })
                .collect(),
        ),
        Mode::TriangleFan => Some(索引list.windows(2).skip(1).map(|二つ| [索引list[0], 二つ[0], 二つ[1]]).collect()),
        Mode::Points | Mode::Lines | Mode::LineLoop | Mode::LineStrip => Some(Vec::new()),
    }
}
