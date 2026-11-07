import { DivC, SpanC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { 送れなかった理由の帯のクラス } from './style.css.ts'

// 送れなかった理由の帯とは、ページが送る前に送らないと決めた理由(ファイルが本文の上限を超えるなど)を、利用者が閉じるまで見せる部品のことである。理由が無い間は何も表示しない。
export class 送れなかった理由の帯 extends DivC {
    private 理由の今: string | undefined
    private readonly 文 = new SpanC()

    constructor(private readonly 状態: 仕様編集のページの状態) {
        super({ class: 送れなかった理由の帯のクラス })
        this.toggleAttribute('hidden', true, '')
        this.childs([this.文, new 押せるボタン('閉じる').onClick(() => this.状態.送れなかった理由を閉じる())])
    }

    映す(): void {
        const 理由 = this.状態.送れなかった理由()
        if (理由 === this.理由の今) return
        this.理由の今 = 理由
        this.toggleAttribute('hidden', 理由 === undefined, '')
        this.文.setTextContent(理由 ?? '')
    }
}
