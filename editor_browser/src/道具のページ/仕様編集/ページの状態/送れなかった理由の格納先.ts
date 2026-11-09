// 送れなかった理由の格納先とは、ページが送る前に、送らないと決めた理由を、利用者が閉じるか次の送信が通るまで持つものである。
// 送った結果が適用したでなかったときの知らせはシェルのお知らせ欄が出すため、ここに入れない。ここに入れるのは、ページが送る前に決めた理由だけである。
export class 送れなかった理由の格納先 {
    private 理由の今: string | undefined

    読む(): string | undefined {
        return this.理由の今
    }

    置く(理由: string): void {
        this.理由の今 = 理由
    }

    // 理由があって消したなら true を返す。
    消す(): boolean {
        const あったか = this.理由の今 !== undefined
        this.理由の今 = undefined
        return あったか
    }
}
