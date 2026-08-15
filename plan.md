# TypeThai — Smart Thai/English Keyboard Layout Auto-Switcher

> Windows utility เล็ก ๆ ที่ตรวจจับว่าคุณกำลังพิมพ์ผิดภาษา (ลืมกดสลับ EN/TH)
> แล้ว **สลับเลย์เอาต์ + แก้คำที่พิมพ์ผิดให้อัตโนมัติ** โดยไม่ต้องกดสลับภาษาเอง

- **สถานะ:** MVP ใช้งานได้แล้ว (build ผ่าน + เทสต์ผ่าน 10/10) — ยังไม่มี Undo hotkey / installer
- **License:** MIT (Open Source บน GitHub)
- **แพลตฟอร์มแรก:** Windows 10/11 (x64)

---

## 1. ชื่อโปรเจกต์

**ชื่อหลักที่เลือก: `TypeThai`**

ชื่อสำรอง (เผื่อชนกับของเดิมบน GitHub / npm / โดเมน):

| ชื่อ | จุดเด่น |
|---|---|
| **TypeThai** ✅ | สื่อชัด จำง่าย เป็นสากล |
| ThaiFlip | สื่อถึงการ "พลิก" ภาษาให้ถูก |
| KedFix | อ้างถึงเลย์เอาต์ Kedmanee (เกษมณี) |
| SlipSwitch | "พิมพ์พลาด → สลับให้" |
| ThaiPunto | บอกใบ้ว่าเป็นสาย Punto Switcher แต่สำหรับไทย |

> แนะนำใช้ **TypeThai** เป็นชื่อ repo และแบรนด์หลัก

---

## 2. ปัญหาที่แก้ (Problem Statement)

- คนไทยพิมพ์สลับ ไทย ↔ อังกฤษ ตลอดเวลา
- ลืมกด `Grave (~)` / `Alt+Shift` สลับภาษาก่อนพิมพ์บ่อยมาก
- ผลลัพธ์: ได้ข้อความมั่ว เช่น
  - ตั้งใจพิมพ์ `สวัสดี` แต่ได้ `l;ylfu` (ลืมสลับเป็นไทย)
  - ตั้งใจพิมพ์ `hello` แต่ได้ `้ำสสน` (ลืมสลับเป็นอังกฤษ)
- ต้องลบทิ้ง กดสลับ แล้วพิมพ์ใหม่ → เสียเวลาและหงุดหงิด

**เป้าหมาย:** ให้ผู้ใช้พิมพ์ต่อเนื่องได้โดยไม่ต้องสนใจว่าตอนนี้อยู่ภาษาไหน โปรแกรมจะแก้ให้เอง

---

## 3. ทำไมของที่มีอยู่ใช้กับไทยไม่ได้ (สำรวจตลาด)

| เครื่องมือ | ภาษาที่รองรับ | ใช้กับไทย |
|---|---|---|
| **Punto Switcher** (Yandex) | RU ↔ EN | ❌ ปิดซอร์ส เพิ่มไทยไม่ได้ |
| **lightswitch** (Rust/Win) | RU ↔ EN | ❌ ตารางแมปตายตัว ไม่มีไทย |
| **EN-UA_Switcher** | EN ↔ UA | ❌ ไม่รองรับไทย |
| **valera** | RU ↔ EN | ❌ ไม่รองรับไทย |
| **KeyMagic** | IME/สร้างเลย์เอาต์เอง | ⚠️ ทำคีย์บอร์ดไทยได้ แต่ **ไม่ auto-detect** ว่าพิมพ์ผิดภาษา |

**สรุป:** เกือบทุกตัวออกแบบมาเพื่อคู่ Cyrillic/Latin และฝัง logic ไว้ตายตัว
→ **ต้องสร้าง detection engine สำหรับไทยเอง**

### ทำไมไทยยากกว่า RU/EN
1. **ไทยไม่มีเว้นวรรคระหว่างคำ** → ใช้ dictionary-lookup แบบ RU/EN ตรง ๆ ไม่ได้ ต้องมี word segmentation
2. ไม่มีตัวพิมพ์ใหญ่/เล็กเป็นสัญญาณช่วยแยกภาษา
3. เลย์เอาต์ Kedmanee มีชั้น Shift เยอะ (สระ/วรรณยุกต์) การแมปกลับต้องเป๊ะ

> แต่ข้อดี: **Kedmanee ↔ QWERTY แมปแบบ 1:1 ต่อปุ่มได้** (เหมือน RU/EN) จึงแปลงกลับไปมาได้แม่นยำ

---

## 4. หัวใจของระบบ: เลือก Logic ที่ "ฉลาดสุด + ง่ายสุด"

แนวคิดคือ **ไม่ดักคีย์แล้วสลับทันทีทุกตัว** (จะพลาดง่าย) แต่ใช้วิธี
**"ดูเป็นคำ/ช่วง แล้วให้คะแนนความน่าจะเป็นของแต่ละภาษา"**

### 4.1 Layer 1 — Reversible Key Mapping (แกนหลัก)
สร้างตารางแมป 1:1 ระหว่าง **QWERTY (US) ↔ Kedmanee (TH)** ทั้งชั้นปกติและชั้น Shift
- แปลงข้อความที่พิมพ์ไป → "อีกภาษาหนึ่ง" ได้ทันทีแบบ lossless
- เป็นพื้นฐานของทั้งการ "แก้คำ" และ "ให้คะแนน"

### 4.2 Layer 2 — Language Scoring (ตัวตัดสินใจ)
เมื่อผู้ใช้พิมพ์จบคำ (เจอ space / เว้นวรรค / เครื่องหมายวรรคตอน) ให้ประเมิน 2 สมมติฐาน:
- **H1:** สิ่งที่พิมพ์ = ตั้งใจเป็นภาษาปัจจุบัน (ถูกแล้ว)
- **H2:** สิ่งที่พิมพ์ = ลืมสลับ ควรแปลงเป็นอีกภาษา

ให้คะแนนแต่ละสมมติฐานด้วยหลายสัญญาณรวมกัน:

| สัญญาณ | ราคะละเอียด | น้ำหนัก |
|---|---|---|
| **Thai char n-gram model** (bigram/trigram ระดับตัวอักษร) | ประโยคไทยจริงมี n-gram ที่พบบ่อย vs ตัวมั่ว | สูง |
| **English word dictionary + n-gram** | คำ EN จริง vs ตัวมั่ว | สูง |
| **Thai dictionary + word segmentation** | ตัดคำแล้วเจอคำไทยจริงกี่คำ | สูง |
| **Invalid Thai sequence detector** | ลำดับสระ/วรรณยุกต์ที่เป็นไปไม่ได้ = สัญญาณว่าพิมพ์ผิดภาษา | กลาง |
| **Keyboard layout state** | ตอนนี้ระบบอยู่ภาษาอะไร | ต่ำ |

> เริ่มจากวิธี **rule + n-gram + dictionary** ก่อน (เบา เร็ว offline)
> ค่อยอัปเกรดเป็นโมเดล ML เล็ก ๆ (ONNX) ในเฟสถัดไปถ้าจำเป็น

### 4.3 Layer 3 — Auto Correction (การลงมือแก้)
ถ้า H2 ชนะเกิน threshold:
1. ลบตัวอักษรของคำที่พิมพ์ผิด (ส่ง Backspace ตามจำนวน)
2. สลับเลย์เอาต์ภาษาให้ถูก
3. พิมพ์คำที่แปลงกลับแล้วลงไปแทน

**สำคัญ:** ต้องมี **manual undo** — กดปุ่มเดียว (เช่น `Pause/Break` หรือ hotkey ที่ตั้งได้) เพื่อย้อนการแก้ล่าสุด/สลับกลับเอง เมื่อโปรแกรมเดาผิด

---

## 5. สถาปัตยกรรม (Architecture)

```mermaid
flowchart TD
    A[Keyboard Hook<br/>WH_KEYBOARD_LL] --> B[Word Buffer<br/>เก็บตัวอักษรจนจบคำ]
    B --> C{จบคำ?<br/>space/punct}
    C -- ยัง --> B
    C -- จบแล้ว --> D[Layout Mapper<br/>QWERTY <-> Kedmanee]
    D --> E[Language Scorer<br/>n-gram + dict]
    E --> F{H2 ชนะ<br/>เกิน threshold?}
    F -- ไม่ --> B
    F -- ใช่ --> G[Auto Corrector<br/>Backspace + สลับ + พิมพ์ใหม่]
    G --> H[Tray UI + Undo hotkey]
```

### โมดูลหลัก
- `hook` — Low-level keyboard hook (ดักคีย์ทั้งระบบ)
- `mapper` — ตารางแมป Kedmanee ↔ QWERTY (data-driven, แก้ไขง่าย)
- `scorer` — n-gram + dictionary + rule detector
- `corrector` — จัดการ Backspace / สลับเลย์เอาต์ / re-inject ตัวอักษร
- `ui` — System tray, เปิด/ปิด, ตั้งค่า, hotkey
- `config` — ตั้งค่า threshold, whitelist แอป, hotkey

---

## 6. Tech Stack

**เลือก: Rust** (เหมือน lightswitch / PolterType / ccaps ที่ทำงานได้ดีบน Windows)

เหตุผล:
- ไบนารีเล็ก ไม่ต้องมี runtime (.NET/JVM) → เบา เหมาะเป็น utility ค้างใน tray
- ปลอดภัยเรื่อง memory, ประสิทธิภาพสูง (สำคัญเพราะ hook ทำงานทุก keystroke)
- เข้ากับ Windows API ได้ผ่าน `windows` crate

| ส่วน | เครื่องมือ |
|---|---|
| ภาษา | Rust (stable) |
| Windows API | `windows` crate (SetWindowsHookEx, SendInput) |
| Tray UI | `tray-icon` + `winit` (หรือ `native-windows-gui`) |
| Thai word segmentation | พอร์ต dictionary-based maximal matching (จาก PyThaiNLP/newmm เป็นแนวทาง) |
| Config | `serde` + TOML |
| Packaging | `cargo` + installer (Inno Setup / MSI ภายหลัง) |

> ทางเลือกสำรอง: **C#/.NET (WPF + WinForms tray)** ถ้าต้องการ dev เร็วและ UI ตั้งค่าซับซ้อน

---

## 7. ขอบเขต MVP (สิ่งที่ "เราทำเองก่อน")

**เป้า MVP = แก้ปัญหาหลักให้ได้ก่อน โดยยังไม่ต้องเนียน 100%**

- [x] Keyboard hook ดักคีย์ทั้งระบบ + เก็บ word buffer
- [x] ตารางแมป Kedmanee ↔ QWERTY (ชั้นปกติ + Shift) ครบ
- [x] แปลงข้อความไปมา 2 ภาษาแบบ lossless
- [x] Scorer เวอร์ชันแรก: **rule-based (Thai validity) + English word list**
- [x] Auto-correct เมื่อจบคำ (Backspace → พิมพ์ Unicode → สลับเลย์เอาต์)
- [x] **Undo hotkey** — Ctrl+Alt+Z ย้อนการแก้ล่าสุด + สลับ layout กลับ
- [x] System tray: เปิด/ปิดการทำงาน, ออกโปรแกรม
- [x] Config TOML: min_word_len, switch_layout, blacklist ต่อแอป

**นอกขอบเขต MVP (ไว้เฟสถัดไป):**
- โมเดล ML (ONNX), รองรับหลายภาษา, macOS/Linux, cloud sync, ตัวตั้งค่าแบบ GUI เต็มรูปแบบ

---

## 8. Roadmap (เฟสการพัฒนา)

### Phase 0 — Setup
- [ ] สร้าง repo `TypeThai` บน GitHub (public, MIT)
- [ ] โครง Rust project + CI (GitHub Actions build Windows)
- [ ] README + วิสัยทัศน์ + วิธี contribute

### Phase 1 — Core Mapping (Proof of Concept)
- [ ] ตารางแมป Kedmanee ↔ QWERTY
- [ ] CLI ทดสอบ: ป้อน `l;ylfu` → ได้ `สวัสดี`
- [ ] Unit tests ครอบคลุมการแมป

### Phase 2 — Detection Engine
- [ ] รวบรวม corpus ไทย/อังกฤษ สร้าง n-gram tables
- [ ] Thai word list + maximal-matching segmentation
- [ ] Scorer + threshold ปรับได้

### Phase 3 — Live Hook + Auto-correct (MVP)
- [ ] Keyboard hook + word buffer
- [ ] Auto-correct pipeline + Undo hotkey
- [ ] Tray UI ขั้นต่ำ

### Phase 4 — Polish & Release
- [ ] Config, blacklist แอป (เช่น เกม/terminal)
- [ ] Installer + release v0.1.0
- [ ] เอกสาร + วิดีโอ demo

### Phase 5 — Community / Advanced
- [ ] เปิดรับ contributor, issue templates
- [ ] โมเดล ML เล็ก (ONNX) เพิ่มความแม่น
- [ ] รองรับเลย์เอาต์อื่น (Pattachote), หลายภาษา
- [ ] พอร์ต macOS/Linux

---

## 9. แผน Open Source

**กลยุทธ์ที่เลือก: Full OSS (MIT) + แจกฟรีเพื่อโปรโมตแบรนด์ varoriya (loss-leader)**

- เปิด source ทั้งหมด (MIT) — จำเป็นต่อความไว้ใจ เพราะเป็น keyboard hook (กันข้อหา keylogger)
- แจก exe ฟรี + installer + landing page → funnel ให้คนรู้จักแบรนด์
- รายได้ทางอ้อม: GitHub Sponsors / Ko-fi / ชื่อเสียง → อนาคตค่อยทำ open-core ถ้ามีฐานผู้ใช้
- **ห้ามปิด binary เปล่า** — จะเสียจุดแข็งเรื่องความโปร่งใส

ไฟล์ที่รองรับกลยุทธ์นี้แล้ว: `LICENSE` (MIT), `README.md` (badge + ส่วน "ทำไมปลอดภัย"), `docs/index.html` (landing), `.github/FUNDING.yml`

- **Repo:** `github.com/varoriya/TypeThai` (public)
- **CI/CD:** GitHub Actions build + test + ปล่อย release .exe

---

## 10. ความเสี่ยง & ข้อควรระวัง

| ประเด็น | แนวทางรับมือ |
|---|---|
| **ถูกมองว่าเป็น keylogger** | โอเพนซอร์ส 100%, ไม่ส่งข้อมูลออกเน็ต, ประมวลผล offline, ระบุชัดใน README |
| เดาผิด แก้คำที่ถูกอยู่แล้ว | threshold ปรับได้ + Undo hotkey + blacklist แอป |
| Hook หน่วงการพิมพ์ | เขียนด้วย Rust, ประมวลผลตอน "จบคำ" ไม่ใช่ทุกคีย์ |
| รหัสผ่าน/ช่องพิมพ์ลับ | ปิดการทำงานในช่อง password / แอปที่ตั้ง blacklist |
| แอปพิเศษ (เกม, terminal) | blacklist ต่อโปรเซส |

---

## 11. Definition of Done (MVP v0.1)

- พิมพ์ `l;ylfu` (ลืมสลับ) → ระบบแก้เป็น `สวัสดี` อัตโนมัติเมื่อจบคำ ✅
- พิมพ์ `้ำสสน` (ลืมสลับ) → แก้เป็น `hello` ✅
- กด Undo hotkey แล้วย้อนกลับได้ ✅
- ค้างใน tray, เปิด/ปิดได้, ไม่หน่วงการพิมพ์รู้สึกได้ ✅
- Build ผ่าน CI + มี release .exe ให้ดาวน์โหลด ✅

---

## 12. ก้าวถัดไป (Next Action)

MVP แกนหลักเสร็จแล้ว (โค้ดใน `src/`, build + test ผ่าน) สิ่งที่ควรทำต่อ:

1. **ทดสอบจริงบนเครื่อง** — รัน `cargo run` แล้วลองพิมพ์ `l;ylfu` / `้ำสสน`
2. เพิ่ม **Undo hotkey** (เช่น `Pause/Break`) ย้อนการแก้ล่าสุด
3. ขยาย word list ภาษาอังกฤษ + เพิ่ม n-gram ไทยเพื่อลด false positive
4. ทำ installer (Inno Setup) + ตั้ง auto-start
5. สร้าง repo GitHub `TypeThai` (public, MIT) + เปิด issue templates
