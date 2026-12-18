import type { ワールド編集状態 } from '../編集モデル/index.ts'
import type { 差し戻し断片 } from './差し戻し断片.ts'
import { apply地形と散布の差し戻し } from './地形と散布の差し戻しの適用.ts'
import { 見下ろし図の差し戻し断片か, apply見下ろし図の差し戻し } from './見下ろし図の差し戻しの適用.ts'


// 操作が触れた資源に応じて、変更前の値を戻す。
export function apply差し戻し(状態: ワールド編集状態, 断片: 差し戻し断片): void {
    if (見下ろし図の差し戻し断片か(断片)) {
        apply見下ろし図の差し戻し(状態, 断片)
    } else {
        apply地形と散布の差し戻し(状態, 断片)
    }
}
