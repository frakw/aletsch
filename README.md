# <img src="assets/logo.svg" width="34" height="34" align="top" alt=""> aletsch 阿萊奇備份器

**阿萊奇備份器**（aletsch）把 LINE **正在顯示**的那個聊天備份成文字。 [aletsch.frakw.work](https://aletsch.frakw.work) · [English](README.en.md)

<p align="center"><img src="assets/demo.svg" alt="aletsch 讀取聊天的動畫：往回捲、讀畫面樹、辨識畫面、互相對照、寫出" width="100%"></p>

<p align="center"><sub>示範中的聊天是虛構的。每看一次畫面做五件事：往回捲 → 讀畫面樹 → 辨識畫面 → 互相對照 → 寫出。</sub></p>

在 LINE 打開要備份的聊天，執行 `aletsch`，然後先不要操作 LINE。aletsch 會把聊天一次半個畫面地往回捲到最前面，讀每一個畫面，再把看到的接成一份完整的紀錄。它不會在 LINE 裡輸入、傳送或改動任何東西，資料也不會離開你的電腦。

照片、影片、貼圖、檔案**不會**備份，只會留下 LINE 寫在那個位置的字（「照片」、檔名）。

## 它怎麼讀

同時用兩種方式，互相補足：

* **App 自己對畫面的描述**（螢幕閱讀器用的畫面樹）：文字、誰說的、幾點，都是精確的。
* **畫面的截圖，交給文字辨識**：App 實際畫出來的字。

三個平台都一樣：保留的是畫面樹的文字，每則訊息再跟截圖對照。JSON 裡每則訊息都有 `seen`（0–100），代表截圖裡也看到了多少，App 描述錯的訊息會因此浮出來。分數低不代表文字錯，多半是辨識沒讀好（表情符號、很短的訊息）。

| | 讀取 | 辨識 | 執行時顯示 |
|---|---|---|---|
| macOS | LINE for Mac，透過輔助使用 | Vision（系統內建） | 聊天旁的小面板 |
| Windows 10/11 | LINE for Windows，透過 UI Automation | Windows.Media.Ocr（系統內建） | 蓋在 LINE 上的遮罩與「停止」鍵 |
| Android | 用 `adb` 連上的裝置 | 辨識服務（`--ocr http://…`） | 手機上不顯示；進度在終端機 |

### 辨識模型

Mac 與 Windows 預設用系統內建的文字辨識。針對聊天畫面另有一個專門調過的模型：**[PPOCRv6_Line](https://github.com/frakw/PPOCRv6_Line)**，以 PP-OCRv6 為基礎、用 LINE 的畫面微調的辨識模型。把它當成服務跑起來，再用 `--ocr http://host:port` 指給 aletsch；Android 上就是用它。

### Android：只看畫面，不問 App（`--source picture`）

Android 上另有一種讀法：完全不向 App 要畫面樹，只靠截圖。aletsch 依聊天畫面的樣子把截圖拆開（訊息在單色的氣泡上、別人的氣泡靠左、自己的靠右、時間在氣泡腳邊、名字在氣泡上方），把氣泡裡的字一行一行切開，交給辨識服務讀。捲動、接合、輸出與畫面樹的讀法共用同一套程式。

```
aletsch --android --source picture --ocr http://host:port
```

辨識服務要能「一張小圖當一行讀」：用 [PPOCRv6_Line](https://github.com/frakw/PPOCRv6_Line) 時，啟動服務要設 `PPOCR_LINE=400`。

這種讀法還在早期，文字完全來自辨識，沒有第二個來源可對照（JSON 裡沒有 `seen`）。目前的限制：

* 桌布有圖案或照片的聊天：開始讀之前會先把聊天往回捲幾個畫面再捲回來，從「訊息會動、桌布不動」把桌布學起來（每個聊天多花半分鐘左右），之後才分得出什麼是畫在桌布上的。聊天太短捲不動、或桌布被訊息遮住太多而學不出來時，會說明並停止。桌布上顏色和氣泡一模一樣的地方（白底氣泡配白色的圖、深色模式配很暗的照片），那裡的氣泡可能找不到。
* 讀到一半接不上（同一則訊息前後兩次讀得不一樣）時會停下來說明，不會把讀到一半的內容當成完整的紀錄交出來；什麼都沒讀到時也一樣。遇到時請改用 `--source tree`，或在 LINE 裡把這個聊天的桌布換成單色。
* 深色模式：氣泡不靠固定顏色找，日期與通知在和桌布一樣暗的底上靠字本身找；在深色模式的手機畫面上量過版面，但還沒有整個聊天從頭讀到尾驗證過。
* 時間與名字：桌布有圖時，時間是到氣泡腳邊固定的位置去讀，讀出來是時間才算數；名字仍要先在桌布上看得出來，被桌布蓋過的名字會漏掉（那則訊息會沒有寄件人）。
* LINE 的字體大小不是預設值時，行距會從畫面上量，但時間與名字的位置還是照預設大小去找。
* 照片、貼圖、影片、檔案只靠外形分辨，分得不準；有些會被當成文字去讀。
* 比一個畫面還高的訊息讀不到。
* 標題太長時畫面上本來就被截斷，讀到的是截斷後的名稱。
* 寄件人的名字也是辨識出來的，同一個人偶爾會被讀成兩種寫法。

預設仍是 `--source tree`。

## 下載

編譯好的程式在 [Releases](https://github.com/frakw/aletsch/releases)：

* **Windows**：`aletsch-windows-x64.zip`。解壓縮後雙擊 `aletsch.exe` 會開視窗；在終端機裡執行則是命令列。第一次執行 Windows 可能會警告程式來源不明（沒有簽章），選「其他資訊 → 仍要執行」。
* **macOS（Apple 晶片）**：`aletsch-macos-arm64.tar.gz`，裡面有 `Aletsch.app`（視窗）與 `aletsch`（命令列）。程式沒有 Apple 開發者簽章，第一次開啟前先執行 `xattr -dr com.apple.quarantine Aletsch.app aletsch`，否則系統會擋下。

用視窗開啟時，備份存到「文件／aletsch」。

## 使用

```
aletsch                      # LINE 在這台電腦上顯示的聊天，存到目前資料夾
aletsch -o ~/backups         # 存到別的資料夾
aletsch --since 2026-01-01   # 只要這一天之後的
aletsch --android            # 用 adb 連著的 Android 裝置上 LINE 顯示的聊天
aletsch --ocr off            # 只用畫面樹，不截圖
aletsch --ocr http://host:port   # 截圖交給辨識服務
aletsch --android --source picture --ocr http://host:port   # Android：只看截圖，不用畫面樹
```

按 Ctrl-C 會停止並保留已讀到的部分。

### 視窗版

下載的程式已含視窗：雙擊開啟，或執行 `aletsch gui`，會有一個小視窗：開始、停止、進度、結果。上面的選項一樣能用（`aletsch gui -o ~/backups`）。自己建置時要加 `--features gui`。

### 輸出

以聊天名稱命名的兩個檔案：

* `[LINE] <名稱>.txt`：LINE 自己「匯出聊天」的格式，其他工具讀得懂。
* `[LINE] <名稱>.json`：同樣的內容，外加每則訊息與截圖相符的程度，以及整個聊天是否讀到開頭、有幾處前後畫面接不上（那裡可能少了訊息）。

### 需要什麼

* **macOS**：在「系統設定 → 隱私權與安全性」裡允許終端機（用 `Aletsch.app` 的話就是允許它）使用*輔助使用*（讀 LINE）與*螢幕與系統錄音*（截圖）。螢幕不能是鎖定狀態。
* **Windows**：LINE 的視窗要開著（可以在其他視窗後面，但不能收到通知區域）。
* **Android**：`adb` 在路徑裡、已允許 USB 偵錯、手機上開著要備份的聊天。

## 限制

* LINE 載入多少就只能讀多少；聊天能往回讀到 LINE 給的最前面。
* 一次傳多張照片的訊息在畫面上是一列，會照 LINE 的描述寫下來。
* 文字訊息在三個平台讀出來相同；照片、貼圖、檔案這類不是文字的訊息，各平台照 LINE 在該平台的說法寫下（Android 是 `[照片]`、`[貼圖]`，電腦版是 LINE 自己的描述），寫法不一樣。
* 時間照裝置上 LINE 顯示的寫，裝置的時區不同，時間就不同。
* 辨識看錯字會拉低一則其實正確的訊息的 `seen`；這個數字告訴你該看哪裡，不是告訴你哪裡錯。
* 不是每則訊息都有 `seen`：只有完整出現在畫面上被拍到的才有。Windows 版一次會跳過好幾個畫面去讀，所以有 `seen` 的訊息比 Mac 少很多；開始後十幾秒內就中斷，可能什麼都還沒讀到。
* Android 上搭配辨識會慢幾倍（每個畫面要多拍一張截圖）。
* LINE 改版後，畫面說的東西可能會變。aletsch 以現在的樣子發佈，不再繼續開發。

## 建置

```
cargo build --release                  # 命令列
cargo build --release --features gui   # 含視窗（GPUI）
```

`assets/make_demo.py` 產生上面的示範動畫；`site/` 是網頁。`android-helper/` 是放到 Android 裝置上快速讀取畫面的小程式，附原始碼與建置方式。

## 授權

MIT。與 LINE 及其公司無關；LINE 是其所有者的商標。
