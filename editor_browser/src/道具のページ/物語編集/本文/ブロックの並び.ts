import { DivC } from 'sengen-ui'
import type { ブロックの表示用の素データ, 章の表示用の素データ, 登場人物の表示用の素データ } from '../../../生成/物語編集.ts'
import type { 入力位置の移動先 } from '../操作/index.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { type ブロックの項目, ブロックの項目を作る } from './ブロック/ブロックの項目.ts'
import type { 本文の操作係 } from './本文の操作係.ts'
import { ブロックの並びのクラス } from './style.css.ts'

// ブロックの並びとは、選んでいる章のブロックを位置の順に縦へ並べた部品の列のことである。
// 映し直すときは DOM を作り直さず、増えたブロックの部品を足し、無くなったブロックと種類が変わったブロックの部品だけを捨てて作り直す。
// 残るブロックの入力欄は、文もフォーカスも触らない(入力中の欄を壊さないため)。
export class ブロックの並び extends DivC {
    private readonly 表 = new Map<string, ブロックの項目>()
    private 順序: string[] = []

    constructor(
        private readonly 状態: 物語編集のページの状態,
        private readonly 操作: 本文の操作係,
    ) {
        super({ class: ブロックの並びのクラス })
    }

    映す(章: 章の表示用の素データ, 登場人物List: readonly 登場人物の表示用の素データ[]): void {
        this.部品を合わせる(章.本文)
        for (const ブロック of 章.本文) {
            const 項目 = this.表.get(ブロック.識別子)
            if (項目 !== undefined && 項目.種類 !== '場面区切り') 項目.部品.映す(ブロック.中身, 登場人物List)
        }
    }

    // ブロックが無い(物語帳に無い・選んでいない章にある)か、入力欄を持たない(場面区切り)ときは、何もしない。
    入力位置を移す(求め: 入力位置の移動先): void {
        const 項目 = this.表.get(求め.ブロック)
        if (項目 !== undefined && 項目.種類 !== '場面区切り') 項目.部品.入力位置を置く(求め.位置)
    }

    private 部品を合わせる(ブロックList: readonly ブロックの表示用の素データ[]): void {
        const 望む種類 = new Map<string, string>(ブロックList.map((ブロック): [string, string] => [ブロック.識別子, ブロック.中身.種類]))
        for (const [識別子, 項目] of this.表) {
            if (望む種類.get(識別子) === 項目.種類) continue
            項目.部品.delete()
            this.表.delete(識別子)
        }
        this.順序 = this.順序.filter((識別子) => this.表.has(識別子))
        ブロックList.forEach((ブロック, 位置) => this.位置へ置く(ブロック, 位置))
    }

    private 位置へ置く(ブロック: ブロックの表示用の素データ, 位置: number): void {
        if (this.順序[位置] === ブロック.識別子) return
        const 既存 = this.表.get(ブロック.識別子)
        if (既存 === undefined) {
            const 項目 = ブロックの項目を作る(ブロック, this.状態, this.操作)
            this.表.set(ブロック.識別子, 項目)
            this.insertChildAt(位置, 項目.部品)
        } else {
            this.moveChildToIndex(既存.部品, 位置)
            this.順序.splice(this.順序.indexOf(ブロック.識別子), 1)
        }
        this.順序.splice(位置, 0, ブロック.識別子)
    }
}
