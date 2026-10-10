import type { 高さ場 } from './高さ場.ts'
import type { Vector3 } from 'three'

// 1本の道路の形へ地形を切り下げ・盛り上げる計算工程。道路スプラインが制御点列・全幅・
// 散布除外バッファを保持した上で自身のメソッド(道路に合わせて切土盛土する)から呼ぶ
// モジュール私有ヘルパーであり、道路スプライン以外から呼んではならない。単独では公開しない
// (編集モデル/index.tsのバレルへは載せない)。
export function 道路に合わせて切土盛土する処理(
    標本点列: readonly Vector3[],
    道路半幅: number,
    なじみ距離: number,
    対象高さ場: 高さ場,
): void {
    if (標本点列.length === 0) return
    for (let gz = 0; gz < 対象高さ場.解像度; gz++) {
        for (let gx = 0; gx < 対象高さ場.解像度; gx++) {
            const wx = gx * 対象高さ場.格子間隔 - 対象高さ場.一辺のメートル / 2
            const wz = gz * 対象高さ場.格子間隔 - 対象高さ場.一辺のメートル / 2
            const 格子添字 = gz * 対象高さ場.解像度 + gx
            const 現在高さ = 対象高さ場.格子データ[格子添字] ?? 0

            let 最小距離 = Number.POSITIVE_INFINITY
            let 目標高さ = 現在高さ
            for (const p of 標本点列) {
                const 距離 = Math.hypot(wx - p.x, wz - p.z)
                if (距離 < 最小距離) {
                    最小距離 = 距離
                    目標高さ = p.y
                }
            }

            if (最小距離 <= 道路半幅) {
                対象高さ場.set格子添字の標高(格子添字, 目標高さ)
            } else if (最小距離 < なじみ距離) {
                const t = (最小距離 - 道路半幅) / (なじみ距離 - 道路半幅)
                const スムースステップ = t * t * (3 - 2 * t)
                対象高さ場.set格子添字の標高(格子添字, 目標高さ * (1 - スムースステップ) + 現在高さ * スムースステップ)
            }
        }
    }
}
