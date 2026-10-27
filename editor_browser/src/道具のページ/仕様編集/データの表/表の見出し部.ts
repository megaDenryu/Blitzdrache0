import { span, th, THeadC, tr, ThC } from 'sengen-ui'
import type { 仕様カラム素データ } from '../../../生成/仕様編集.ts'
import { 見出しセルのクラス, 見出し削除列のクラス, 見出しの型ラベルのクラス } from './style.css.ts'

// 見出しセルとは、表の見出しの、カラム1つぶんのセルのことである。カラムのキーと型の名前を見せる。
class 見出しセル extends ThC {
    constructor(カラム: 仕様カラム素データ) {
        super({ class: 見出しセルのクラス })
        this.childs([span({ text: カラム.key }), span({ class: 見出しの型ラベルのクラス, text: `(${カラム.type})` })])
    }
}

// 表の見出し部とは、データの表の見出し行を持つ部分のことである。カラムの並びや型が変わったときだけ作り直す。
export class 表の見出し部 extends THeadC {
    作り直す(カラムList: readonly 仕様カラム素データ[]): void {
        this.clearChildren()
        this.child(tr().childs([...カラムList.map((カラム) => new 見出しセル(カラム)), th({ class: 見出し削除列のクラス })]))
    }
}
