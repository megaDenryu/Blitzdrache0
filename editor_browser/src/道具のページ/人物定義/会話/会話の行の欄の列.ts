import { DivC } from 'sengen-ui'
import type { 会話の種類の素データKind } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import type { 会話の列の内容 } from './会話の列の内容.ts'
import { 会話の行の欄 } from './会話の行の欄.ts'
import { 行の欄の列のクラス } from './style.css.ts'

// 会話の行の欄の列とは、会話の行を位置の順に縦へ並べた、会話の行の欄の列のことである。
// 行は識別子を持たず位置で指すので、欄は位置ごとに1つ持つ。行が増えたら末尾に欄を足し、減ったら末尾の欄だけを捨てる。
// 残る欄は作り直さず、文もフォーカスも触らない(入力中の欄を壊さないため)。
export class 会話の行の欄の列 extends DivC {
    private readonly 欄List: 会話の行の欄[] = []

    constructor(
        private readonly 状態: 人物定義のページの状態,
        private readonly 会話の種類: 会話の種類の素データKind,
    ) {
        super({ class: 行の欄の列のクラス })
    }

    映す(内容: 会話の列の内容): void {
        while (this.欄List.length < 内容.行List.length) {
            const 欄 = new 会話の行の欄(this.状態, this.会話の種類, this.欄List.length)
            this.欄List.push(欄)
            this.child(欄)
        }
        while (this.欄List.length > 内容.行List.length) this.欄List.pop()?.delete()
        this.欄List.forEach((欄) => 欄.映す(内容))
    }
}
