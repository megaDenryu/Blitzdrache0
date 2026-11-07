// 送信中の記録とは、ファイルタブの窓口が送っている途中のコマンドの送信(送り始めてから、結果を返すまで)を持ち、全部が終わるのを待たせるもののことである。
// 保存・取り消し・やり直しは、タブの今の基準で送るため、送っている途中のコマンドの送信が終わる前に送ると、先に着いた側が後に着いた側を 409 にするか、最後の文を含まずに保存される。
// 窓口の送信は結果を返すまで必ず終わる(映し終えの待ちが必ず終わる)ため、待ちは残らない。
export class 送信中の記録 {
    private readonly 送信Set = new Set<Promise<unknown>>()

    // 送信を送っている途中の送信として数え、終わったら外す。送信自身をそのまま返す。
    追う<結果>(送信: Promise<結果>): Promise<結果> {
        this.送信Set.add(送信)
        const 外す = (): void => {
            this.送信Set.delete(送信)
        }
        void 送信.then(外す, 外す)
        return 送信
    }

    // 待っている間に新しく送り始めた送信も待つ。
    async 全部が終わるまで待つ(): Promise<void> {
        while (this.送信Set.size > 0) {
            await Promise.allSettled([...this.送信Set])
        }
    }
}
