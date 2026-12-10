// 送らなかった操作の知らせの文とは、位置で指す操作を、位置がずれたために送らなかったことを、利用者へ知らせる文のことである。
export const 送らなかった操作の知らせの文 = '画面が変わったので、この操作は送らなかった。もう一度操作する'

// 操作を送らなかった知らせとは、送らなかった操作の知らせの文を、利用者が閉じるか、次の操作が適用されるまで持つものである。
export class 操作を送らなかった知らせ {
    private 文の今: string | undefined

    文(): string | undefined {
        return this.文の今
    }

    置く(文: string): void {
        this.文の今 = 文
    }

    消す(): void {
        this.文の今 = undefined
    }
}
