import { TBodyC } from 'sengen-ui'
import type { 仕様データの素データ, 仕様バリアント素データ } from '../../../生成/仕様編集.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import type { セルの種類 } from './セルの種類.ts'
import { 表の行 } from './表の行.ts'

// 表の本体とは、データの表の行を持つ部分のことである。映し直すときは、行の数を末尾で合わせ、中身だけを書き換える。
// 行の数が変わっても既存の行を作り直さないため、打っている途中のセルの入力欄とフォーカスを残せる。カラムのセルの種類が変わるときは、種類が変わった列のセルだけを作り直す。
export class 表の本体 extends TBodyC {
    private readonly 行List: 表の行[] = []
    private 種類List: readonly セルの種類[] = []

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        private readonly 操作: 仕様編集の操作係,
    ) {
        super()
    }

    種類を合わせる(新しい種類List: readonly セルの種類[]): void {
        const 前の種類List = this.種類List
        this.種類List = 新しい種類List
        this.行List.forEach((行) => 行.種類を合わせる(前の種類List, 新しい種類List))
    }

    映す(位置: バリアントの位置, バリアント: 仕様バリアント素データ, ファイル: 仕様データの素データ): void {
        while (this.行List.length < バリアント.rows.length) {
            const 行 = new 表の行(this.状態, this.操作, this.行List.length, this.種類List)
            this.行List.push(行)
            this.child(行)
        }
        while (this.行List.length > バリアント.rows.length) this.行List.pop()?.delete()
        this.行List.forEach((行) => 行.映す(位置, バリアント, ファイル))
    }
}
