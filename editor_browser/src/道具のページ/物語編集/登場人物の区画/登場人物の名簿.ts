import { DivC } from 'sengen-ui'
import type { 登場人物の表示用の素データ } from '../../../生成/物語編集.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 名簿の並びのクラス } from './style.css.ts'
import { 登場人物の行 } from './登場人物の行.ts'

// 登場人物の名簿とは、登場人物を物語帳の並びの順に縦へ並べた、登場人物の行の列のことである。
// 映し直すときは DOM を作り直さず、増えた登場人物の行を足し、無くなった登場人物の行だけを捨てる。残る行の入力欄は、文もフォーカスも触らない(入力中の欄を壊さないため)。
export class 登場人物の名簿 extends DivC {
    private readonly 表 = new Map<string, 登場人物の行>()
    private 順序: string[] = []

    constructor(private readonly 状態: 物語編集のページの状態) {
        super({ class: 名簿の並びのクラス })
    }

    映す(登場人物List: readonly 登場人物の表示用の素データ[]): void {
        const 残す識別子 = new Set(登場人物List.map((登場人物) => 登場人物.識別子))
        for (const [識別子, 行] of this.表) {
            if (残す識別子.has(識別子)) continue
            行.delete()
            this.表.delete(識別子)
        }
        this.順序 = this.順序.filter((識別子) => this.表.has(識別子))
        登場人物List.forEach((登場人物, 位置) => this.位置へ置く(登場人物.識別子, 位置))
        this.表.forEach((行) => 行.映す())
    }

    private 位置へ置く(識別子: string, 位置: number): void {
        if (this.順序[位置] === 識別子) return
        const 既存 = this.表.get(識別子)
        if (既存 === undefined) {
            const 行 = new 登場人物の行(識別子, this.状態)
            this.表.set(識別子, 行)
            this.insertChildAt(位置, 行)
        } else {
            this.moveChildToIndex(既存, 位置)
            this.順序.splice(this.順序.indexOf(識別子), 1)
        }
        this.順序.splice(位置, 0, 識別子)
    }
}
