//! @explain @contract グリッド座標(行・列)⇔線形添字。行0が上端、列0が左端(判断52)。

pub(super) fn calc線形添字(一辺粒子数: usize, 行: usize, 列: usize) -> usize {
    行 * 一辺粒子数 + 列
}
