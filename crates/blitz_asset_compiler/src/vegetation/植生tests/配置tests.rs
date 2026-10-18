//! 配置生成の検査。受け取れない個体数を拒むことを見る。

use crate::vegetation::placement;

#[test]
fn 個体数0と上限超えを拒否する() {
    assert!(placement::try_calc配置列(0).is_err());
    assert!(placement::try_calc配置列(usize::MAX).is_err());
}
