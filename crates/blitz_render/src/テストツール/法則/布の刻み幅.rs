//! 布の刻み幅が正の有限の秒だけを通し、刻み幅の2乗の逆数を導くことの検査。0と負と非数を拒まないと、GPUの積分の逆数が無限大か非数になり、布全体が壊れる。

use crate::布素材def::布の刻み幅;
use blitz_math::秒;

#[test]
fn 正の刻み幅だけを通し2乗の逆数を導く() {
    let 刻み幅 = 布の刻み幅::try_new(秒::new(0.5));
    assert!(matches!(刻み幅, Ok(刻み幅) if 刻み幅.刻み幅の2乗の逆数() == 4.0));
    assert!(布の刻み幅::try_new(秒::new(0.0)).is_err());
    assert!(布の刻み幅::try_new(秒::new(-1.0)).is_err());
    assert!(布の刻み幅::try_new(秒::new(f32::NAN)).is_err());
}
