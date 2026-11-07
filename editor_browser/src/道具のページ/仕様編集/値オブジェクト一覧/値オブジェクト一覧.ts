import { div, DivC, span } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { 値オブジェクトのチップ } from './値オブジェクトのチップ.ts'
import { 値オブジェクト一覧の見出しのクラス, 値オブジェクト一覧のクラス, 値オブジェクトのチップの並びのクラス } from './style.css.ts'

// 値オブジェクト一覧とは、選んでいるシートの値オブジェクト(独自型・列挙)を、追加する操作と値オブジェクトのチップの並びで編集する区画のことである。
// チップの数が変わったときだけ末尾で足し引きし、既存のチップを作り直さない(入力の途中の名前などが消えるため)。
export class 値オブジェクト一覧 extends DivC {
    private readonly チップの並び = div({ class: 値オブジェクトのチップの並びのクラス })
    private readonly チップList: 値オブジェクトのチップ[] = []

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        private readonly 操作: 仕様編集の操作係,
    ) {
        super({ class: 値オブジェクト一覧のクラス })
        const 追加のボタン = new 押せるボタン('+ 独自型追加').onClick(() => {
            const シート = 状態.選んでいるシート()
            if (シート !== undefined) 操作.定義.値オブジェクトを追加する(シート.id)
        })
        this.childs([
            div({ class: 値オブジェクト一覧の見出しのクラス }).childs([span({ text: '独自型(値オブジェクト・列挙)の定義' }), 追加のボタン]),
            this.チップの並び,
        ])
    }

    映す(ファイル: 仕様データの素データ): void {
        const シート = this.状態.選んでいるシート()
        if (シート === undefined) return
        while (this.チップList.length < シート.valueObjects.length) {
            const チップ = new 値オブジェクトのチップ(this.状態, this.操作)
            this.チップList.push(チップ)
            this.チップの並び.child(チップ)
        }
        while (this.チップList.length > シート.valueObjects.length) this.チップList.pop()?.delete()
        this.チップList.forEach((チップ, 位置) => チップ.映す(シート.id, 位置, シート.valueObjects[位置], ファイル))
    }
}
