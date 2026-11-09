import { DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 区画の開閉欄のクラス } from './style.css.ts'

// 区画の開閉欄とは、広い画面の最上段に置く、登場人物の区画とキー割り当ての区画を開閉するボタンを並べた欄のことである。
// 押すと、ページの状態の見せ方の開閉を切り替える。映すとき、開いているかをボタンの押された状態(aria-pressed)へ映す。
export class 区画の開閉欄 extends DivC {
    private readonly 登場人物ボタン: 押せるボタン
    private readonly キー割り当てボタン: 押せるボタン

    constructor(private readonly 状態: 物語編集のページの状態) {
        super({ class: 区画の開閉欄のクラス })
        this.登場人物ボタン = new 押せるボタン('登場人物').onClick(() => 状態.見せ方.登場人物の区画の開閉を切り替える())
        this.キー割り当てボタン = new 押せるボタン('キー割り当て').onClick(() => 状態.見せ方.キー割り当ての区画の開閉を切り替える())
        this.childs([this.登場人物ボタン, this.キー割り当てボタン])
    }

    映す(): void {
        this.登場人物ボタン.setAttribute('aria-pressed', String(this.状態.見せ方.登場人物の区画を開いているか()))
        this.キー割り当てボタン.setAttribute('aria-pressed', String(this.状態.見せ方.キー割り当ての区画を開いているか()))
    }
}
