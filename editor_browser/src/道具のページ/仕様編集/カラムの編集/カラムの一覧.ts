import { DivC } from 'sengen-ui'
import type { 仕様データの素データ, 仕様バリアント素データ, 値オブジェクト素データ } from '../../../生成/仕様編集.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { カラムのチップ } from './カラムのチップ.ts'
import { カラムの一覧のクラス } from './style.css.ts'

// カラムの一覧とは、バリアント1つのカラムのチップを位置の順に並べた部品のことである。
// チップの数が変わったときだけ末尾で足し引きし、既存のチップを作り直さない(入力の途中のキーなどが消えるため)。
export class カラムの一覧 extends DivC {
    private readonly チップList: カラムのチップ[] = []

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        private readonly 操作: 仕様編集の操作係,
    ) {
        super({ class: カラムの一覧のクラス })
    }

    映す(位置: バリアントの位置, バリアント: 仕様バリアント素データ, 値オブジェクト: readonly 値オブジェクト素データ[], ファイル: 仕様データの素データ): void {
        while (this.チップList.length < バリアント.columns.length) {
            const チップ = new カラムのチップ(this.状態, this.操作)
            this.チップList.push(チップ)
            this.child(チップ)
        }
        while (this.チップList.length > バリアント.columns.length) this.チップList.pop()?.delete()
        this.チップList.forEach((チップ, カラム位置) => チップ.映す(位置, カラム位置, バリアント.columns[カラム位置], 値オブジェクト, ファイル))
    }
}
