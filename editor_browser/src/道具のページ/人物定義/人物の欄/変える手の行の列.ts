import { DivC } from 'sengen-ui'
import type { 変える手の素データ, 変える手の素データKind } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 行の列のクラス } from './style.css.ts'
import { 変える手の行 } from './変える手の行.ts'

// 変える手の行の列とは、動機の変える手を、素データの順に縦へ並べた、変える手の行の列のことである。
// 映し直すときは DOM を作り直さず、増えた手の行を足し、無くなった手の行だけを捨てる。残る行の入力欄は、文もフォーカスも触らない(入力中の欄を壊さないため)。
export class 変える手の行の列 extends DivC {
    private readonly 行Map = new Map<変える手の素データKind, 変える手の行>()
    private 順序: 変える手の素データKind[] = []

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 行の列のクラス })
    }

    映す(変える手List: readonly 変える手の素データ[]): void {
        const 残す手 = new Set(変える手List.map((手) => 手.種類))
        for (const [手, 行] of this.行Map) {
            if (残す手.has(手)) continue
            行.delete()
            this.行Map.delete(手)
        }
        this.順序 = this.順序.filter((手) => this.行Map.has(手))
        変える手List.forEach((手, 位置) => this.位置へ置く(手.種類, 位置))
        this.行Map.forEach((行) => 行.映す())
    }

    private 位置へ置く(手: 変える手の素データKind, 位置: number): void {
        if (this.順序[位置] === 手) return
        const 既存 = this.行Map.get(手)
        if (既存 === undefined) {
            const 行 = new 変える手の行(手, this.状態)
            this.行Map.set(手, 行)
            this.insertChildAt(位置, 行)
        } else {
            this.moveChildToIndex(既存, 位置)
            this.順序.splice(this.順序.indexOf(手), 1)
        }
        this.順序.splice(位置, 0, 手)
    }
}
