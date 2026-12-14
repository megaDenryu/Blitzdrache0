import { type コマンドの列を作った結果, コマンドの列を作る, type 送る要求 } from '../操作/index.ts'
import type { 下書き帳 } from './下書き帳.ts'
import type { 映した内容と窓口, 送り先 } from './映した内容と窓口.ts'
import type { 送信結果の反映 } from './送信結果の反映.ts'

// 物語帳の送り手とは、最後に映した物語帳と、送信の列を持ち、利用者の1つの操作ごとに、送る直前に、最後に映した物語帳と下書きからコマンドの列を作って直列に送るもののことである。
// 送るのは、配置が生きていて窓口が結ばれている間だけである。配置が無い間は、列を止めて待つ。
// 送る基準は、シェルが、このページが最後に映した物語帳の基準にそろえる。窓口は、シェルが結果を映し終えてから「適用した」を返すため、次の操作は前の操作の結果へ当たる。
// 送った結果が適用したでなければ、文字の欄の確定は未送信の下書きとして残し、文字の欄でない操作は捨てる。どちらも自動では送り直さず、購読者へ知らせて映し直させる。
export class 物語帳の送り手 {
    private 動いているか = false
    private readonly 待ち: 送る要求[] = []

    constructor(
        private readonly 映し: 映した内容と窓口,
        private readonly 下書き帳: 下書き帳,
        private readonly 反映: 送信結果の反映,
        private readonly 変化の知らせ先: () => void,
    ) {}

    // 送信が動いているか、列に待っている要求がある間は真である。
    送信中か(): boolean {
        return this.動いているか || this.待ち.length > 0
    }

    // 映すが届いたとき、止まっていた列を進める。
    再開する(): void {
        void this.排出する()
    }

    積む(要求: 送る要求): void {
        this.待ち.push(要求)
        this.変化の知らせ先()
        void this.排出する()
    }

    private async 排出する(): Promise<void> {
        if (this.動いているか) return
        this.動いているか = true
        let 処理した = false
        try {
            for (let 先 = this.映し.送り先を探す(); 先 !== undefined && this.待ち.length > 0; 先 = this.映し.送り先を探す()) {
                const 要求 = this.待ち.shift()
                if (要求 === undefined) continue
                処理した = true
                await this.要求を1つ処理する(要求, 先)
            }
        } finally {
            this.動いているか = false
            if (処理した) this.変化の知らせ先()
        }
    }

    private async 要求を1つ処理する(要求: 送る要求, 先: 送り先): Promise<void> {
        const 作った = this.作る(要求, 先)
        switch (作った.種類) {
            case '食い違った':
                this.反映.食い違った(作った.変更先)
                break
            case '分割を送れない':
                this.反映.分割を送れなかった(作った.変更先)
                break
            case '送らない':
                this.反映.文が物語帳へ入った(作った.帳と同じ文)
                break
            case '送る': {
                this.反映.文が物語帳へ入った(作った.帳と同じ文)
                this.変化の知らせ先()
                const 結果 = await 先.窓口.コマンドの列を送る(作った.コマンドの列)
                if (結果.種類 === '適用した') this.反映.適用された(作った.送る下書き, 作った.適用後)
                else this.反映.適用されなかった(作った.送る下書き)
                break
            }
        }
        this.変化の知らせ先()
    }

    // コマンドの列を作る関数が投げても、列を止めない。列に残る後続の要求を送れなくするより、投げた要求1つを捨てて、誤りを見えるところへ出す。
    private 作る(要求: 送る要求, 先: 送り先): コマンドの列を作った結果 {
        try {
            return コマンドの列を作る(要求, 先.帳, this.下書き帳)
        } catch (誤り) {
            console.error('物語編集のコマンドの列を作れなかった', 誤り)
            return { 種類: '送らない', 帳と同じ文: [] }
        }
    }
}
