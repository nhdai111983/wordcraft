//! NexusOffice: Vietnamese for interface strings the Nexus branches added or re-worded.
//!
//! Upstream moved every interface catalog to craft-i18n (`CRAFT_I18N_DIR`) and deleted the
//! in-repo `i18n/*.tsv` files the Nexus branches used to add rows to. The rows live here instead,
//! one overlay over the Vietnamese catalog: [`super::tr`] (and so `tl!`) looks a key up here first
//! when the interface is in Vietnamese, then in craft-i18n. Keys are the English source strings,
//! exactly as the code passes them; `{name}` placeholders stay as they are. Rows that craft-i18n's
//! Vietnamese catalog gains with the same wording can be removed from here.

use std::collections::HashMap;
use std::sync::LazyLock;

/// (English key, Vietnamese).
const ROWS: &[(&str, &str)] = &[
    (
        "{n} more places look like this; change their style to change them all at once.",
        "Còn {n} chỗ khác giống định dạng này; sửa kiểu để đổi tất cả cùng lúc.",
    ),
    (
        "Read Aloud needs a speech program: install espeak-ng or Speech Dispatcher from your distribution's packages",
        "Đọc to cần một chương trình giọng đọc: hãy cài espeak-ng hoặc Speech Dispatcher từ kho phần mềm của hệ thống",
    ),
    ("Read Aloud couldn't find the system's speech program", "Đọc to không tìm thấy chương trình giọng đọc của hệ thống"),
    // Labels the click sweep of 2026-12-23 found in English.
    ("Comments from the document properties", "Nhận xét lấy từ thuộc tính tài liệu"),
    ("Keywords from the document properties", "Từ khóa lấy từ thuộc tính tài liệu"),
    ("Who last saved the document", "Người lưu tài liệu lần cuối"),
    ("How many characters the document holds", "Số ký tự trong tài liệu"),
    ("How many times the document has been saved", "Số lần tài liệu đã được lưu"),
    ("Subject from the document properties", "Chủ đề lấy từ thuộc tính tài liệu"),
    ("Hollow letters", "Chữ rỗng"),
    ("0 1 2 3 (Arabic)", "0 1 2 3 (thường dùng)"),
    ("٠ ١ ٢ ٣ (Hindi)", "٠ ١ ٢ ٣ (Ả Rập)"),
    ("Right Triangle", "Tam giác vuông"),
    ("Left Arrow", "Mũi tên trái"),
    ("Up Arrow", "Mũi tên lên"),
    ("Down Arrow", "Mũi tên xuống"),
    ("Picture Frame", "Khung ảnh"),
    ("Circle with a Cross", "Vòng tròn có dấu cộng"),
    ("there are no tracked changes", "tài liệu chưa có thay đổi nào được theo dõi"),
    ("There are no tracked changes in this document.", "Tài liệu chưa có thay đổi nào được theo dõi."),
    ("there are no comments", "tài liệu chưa có nhận xét nào"),
    ("no comment here", "không có nhận xét ở vị trí này"),
    ("Double spacing", "Gấp đôi"),
    ("Open spacing", "Thoáng"),
    ("Portrait page", "Dọc"),
    ("Landscape page", "Ngang"),
    ("Text from File", "Chèn nội dung từ tệp"),
    ("this document has no footnotes", "tài liệu chưa có chú thích chân trang"),
    ("this document has no footnotes or endnotes", "tài liệu chưa có chú thích nào"),
    ("This document has no pictures or shapes.", "Tài liệu chưa có ảnh hay hình nào."),
    ("Show All", "Hiện tất cả"),
    ("Hide All", "Ẩn tất cả"),
    ("Simple shadow", "Bóng đơn giản"),
    ("Ignore Once", "Bỏ qua lần này"),
    ("Paragraphs to sort: {n}", "Số đoạn sẽ sắp xếp: {n}"),
    ("Uppercase", "CHỮ HOA"),
    ("Lowercase", "chữ thường"),
    ("First capital", "Viết hoa chữ đầu"),
    ("Title case", "Viết Hoa Mỗi Từ"),
    ("Separate text with", "Tách chữ tại"),
    ("Page number", "Số trang"),
    ("Above/below", "Ở trên/ở dưới"),
    ("Bookmark text", "Chữ của dấu trang"),
    ("Entire caption", "Toàn bộ chú thích"),
    ("Only label and number", "Chỉ nhãn và số"),
    ("Automatically as you type", "Tự động khi gõ"),
    ("Type a command, e.g. \"insert table\"", "Gõ tên lệnh, ví dụ \"chèn bảng\""),
    ("Hanging", "Treo"),
    ("Tabs", "Mốc tab"),
    ("Footnote and Endnote", "Tùy chọn chú thích"),
    ("Word sources", "Nguồn trích dẫn của Word"),
    ("Ink to Math", "Mực thành công thức"),
    ("Block Authors", "Khóa vùng theo tác giả"),
    ("Scrolling", "Cuộn"),
    ("Booklet (left binding)", "Sách nhỏ (đóng gáy trái)"),
    ("Booklet (right binding)", "Sách nhỏ (đóng gáy phải)"),
    ("Define New Bullet…", "Tạo dấu đầu dòng mới…"),
    ("Change to Level 1", "Đổi sang cấp 1"),
    ("Change to Level 2", "Đổi sang cấp 2"),
    ("Change to Level 3", "Đổi sang cấp 3"),
    ("Change to Level 4", "Đổi sang cấp 4"),
    ("Change to Level 5", "Đổi sang cấp 5"),
    ("Level 1", "Cấp 1"),
    ("Level 2", "Cấp 2"),
    ("Level 3", "Cấp 3"),
    ("Brightness, contrast and sharpness", "Độ sáng, tương phản và độ nét"),
    ("Brighter +20%", "Sáng hơn +20%"),
    ("Darker −20%", "Tối hơn −20%"),
    ("More Contrast +20%", "Tăng tương phản +20%"),
    ("Less Contrast −20%", "Giảm tương phản −20%"),
    ("Saturation and recolor", "Độ bão hòa và đổi màu"),
    ("Full Saturation 100%", "Bão hòa đủ 100%"),
    ("Muted 50%", "Nhạt màu 50%"),
    ("Gray 0%", "Xám 0%"),
    ("Vivid 200%", "Rực màu 200%"),
    ("Picture transparency", "Độ trong suốt của ảnh"),
    ("Frames and effects", "Khung và hiệu ứng"),
    ("Simple Frame", "Khung đơn giản"),
    ("Thick Frame", "Khung dày"),
    ("Rounded", "Bo góc"),
    ("Soft Edge", "Viền mềm"),
    ("Picture border", "Viền ảnh"),
    ("Thin", "Mảnh"),
    (
        "Nexus Docs can't change the default apps here; use your system's settings",
        "Nexus Docs không đổi được ứng dụng mặc định ở đây; hãy dùng cài đặt của hệ thống",
    ),
    ("Zotero works with the Nexus Docs desktop app", "Zotero chỉ dùng được với Nexus Docs trên máy tính"),
    ("Nexus Docs closed the document", "Nexus Docs đã đóng tài liệu"),
    ("Zotero isn't asking anything", "Zotero không hỏi gì"),
    ("Latin-1 Supplement", "Latin-1 bổ sung"),
    ("Latin Extended-A", "Latin mở rộng A"),
    ("Latin Extended-B", "Latin mở rộng B"),
    ("IPA Extensions", "Phiên âm quốc tế"),
    ("Spacing Modifier Letters", "Chữ bổ nghĩa có khoảng"),
    ("Combining Diacritical Marks", "Dấu kết hợp"),
    ("Greek and Coptic", "Hy Lạp và Copt"),
    ("Cyrillic", "Chữ Kirin"),
    ("Phonetic Extensions", "Phiên âm mở rộng"),
    ("Latin Extended Additional", "Latin mở rộng bổ sung (có chữ Việt)"),
    ("Greek Extended", "Hy Lạp mở rộng"),
    ("General Punctuation", "Dấu câu chung"),
    ("Superscripts and Subscripts", "Chỉ số trên và dưới"),
    ("Currency Symbols", "Ký hiệu tiền tệ"),
    ("Letterlike Symbols", "Ký hiệu dạng chữ"),
    ("Number Forms", "Dạng số"),
    ("Mathematical Operators", "Toán tử toán học"),
    ("Miscellaneous Technical", "Ký hiệu kỹ thuật"),
    ("Enclosed Alphanumerics", "Chữ số trong khung"),
    ("Box Drawing", "Nét vẽ khung"),
    ("Block Elements", "Khối đặc"),
    ("Geometric Shapes", "Hình học"),
    ("Miscellaneous Symbols", "Ký hiệu khác"),
    ("Dingbats", "Ký hiệu trang trí"),
    ("Supplemental Arrows", "Mũi tên bổ sung"),
    ("Braille Patterns", "Chữ nổi Braille"),
    ("Supplemental Mathematical Operators", "Toán tử toán học bổ sung"),
    ("CJK Symbols and Punctuation", "Ký hiệu và dấu câu CJK"),
    ("CJK Unified Ideographs", "Chữ Hán CJK"),
    ("Hangul Syllables", "Âm tiết Hangul"),
    ("Private Use Area", "Vùng dùng riêng"),
    ("Alphabetic Presentation Forms", "Dạng trình bày chữ cái"),
    ("Halfwidth and Fullwidth Forms", "Dạng nửa và toàn chiều rộng"),
    ("Specials", "Ký tự đặc biệt"),
    ("Mathematical Alphanumeric Symbols", "Chữ và số toán học"),
    ("Emoji and Pictographs", "Biểu tượng cảm xúc và hình vẽ"),
    // The Navigation pane's count and File › Print › Scale to paper size.
    ("{n} result|{n} results", "{n} kết quả"),
    ("No Scaling", "Không co giãn"),
    // Review › Language and the status bar name vi-VN documents (NX-UI.6).
    ("Vietnamese", "Tiếng Việt"),
    // Strings the picture-by-picture QC of 2026-12-23 found in English.
    ("Export as One Long Picture", "Xuất thành một ảnh dài"),
    ("Delete the column and use cell margins instead", "Xóa cột này và dùng lề ô thay thế"),
    ("Delete the row and use cell margins or spacing instead", "Xóa hàng này và dùng lề ô hoặc khoảng cách thay thế"),
    (
        "Describe it in the Alt Text pane (object.altText), or mark it decorative",
        "Mô tả trong ngăn Văn bản thay thế, hoặc đánh dấu là hình trang trí",
    ),
    ("Give it a title or description (table.altText)", "Đặt tiêu đề hoặc mô tả cho bảng"),
    ("Place it in line with text (Layout › Wrap Text)", "Đặt cùng dòng với văn bản (Bố trí › Ngắt dòng quanh hình)"),
    ("Repeat the first row as a header row (table.repeatHeader)", "Lặp lại hàng đầu làm hàng tiêu đề"),
    ("Split the merged cells (Table Layout › Merge)", "Tách các ô đã gộp (Bố trí bảng › Gộp)"),
    (
        "Use Space Before/After (Layout › Paragraph) or a page break instead of empty paragraphs",
        "Dùng khoảng cách trước/sau đoạn (Bố trí › Đoạn) hoặc ngắt trang thay cho các đoạn trống",
    ),
    ("Use a darker or lighter text colour, or change the shading behind it", "Dùng màu chữ đậm hơn hoặc nhạt hơn, hoặc đổi màu nền phía sau"),
    ("Use the next heading level down, so the outline has no gaps", "Dùng cấp tiêu đề kế tiếp để dàn ý không bị nhảy cấp"),
    // Insert › Screenshot as a screen clipping (nexus_screen_clip).
    ("Screenshot", "Ảnh chụp màn hình"),
    ("Screen Clipping", "Cắt màn hình"),
    ("Select an area of the screen; it is inserted here.", "Chọn một vùng trên màn hình; ảnh sẽ được chèn vào đây."),
    ("Screen clipping inserted", "Đã chèn ảnh cắt màn hình"),
    ("No screen clipping was taken.", "Chưa cắt màn hình nào."),
    ("The screen clipping couldn't be inserted.", "Không chèn được ảnh cắt màn hình."),
    ("No screen clipping tool was found on this computer.", "Không tìm thấy công cụ cắt màn hình trên máy này."),
    ("Screen clipping works in the desktop app.", "Cắt màn hình chỉ dùng được trong ứng dụng trên máy tính."),
    // What a command did, said in the status bar's live region (NexusOffices#223).
    ("Table of contents updated", "Đã cập nhật mục lục"),
    ("Table of figures updated", "Đã cập nhật danh mục hình"),
    ("Table of authorities updated", "Đã cập nhật danh mục trích dẫn"),
    ("Set as the default for new documents", "Đã đặt làm mặc định cho tài liệu mới"),
    ("Comment deleted", "Đã xóa nhận xét"),
    ("Convert\nEncoding", "Chuyển\nmã"),
    ("Convert Vietnamese Encoding", "Chuyển mã tiếng Việt"),
    (
        "This document uses old TCVN3 or VNI fonts: Review › Convert Encoding turns it into Unicode.",
        "Văn bản này dùng phông TCVN3 hoặc VNI cũ: bấm Xem lại › Chuyển mã để đổi sang Unicode.",
    ),
    ("No text in TCVN3 or VNI fonts was found.", "Không thấy chữ nào ở phông TCVN3 hay VNI."),
    ("Vietnamese text converted to Unicode", "Đã chuyển chữ tiếng Việt sang Unicode"),
    // The Recover page (File › Recover, NX-UI.8 / NX-UI.11).
    ("Recover documents", "Khôi phục tài liệu"),
    ("Restore opens an unsaved copy. Your original file stays unchanged.", "Khôi phục sẽ mở một bản sao chưa lưu. Tệp gốc của bạn giữ nguyên."),
    ("Recovery is disabled while this document has a password.", "Tính năng khôi phục tắt khi tài liệu này có mật khẩu."),
    ("Local recovery is unavailable or still loading.", "Bản khôi phục trên máy chưa dùng được hoặc đang tải."),
    ("No recovery copies.", "Không có bản khôi phục nào."),
    ("Recovery copy", "Bản khôi phục"),
    ("Discard…", "Loại bỏ…"),
    ("Continue without restoring", "Tiếp tục, không khôi phục"),
    ("Untitled draft", "Bản nháp chưa đặt tên"),
    ("Back", "Quay lại"),
    ("Discard recovery copy", "Loại bỏ bản khôi phục"),
    ("Discard the recovery copy of {name}?", "Loại bỏ bản khôi phục của {name}?"),
    ("This cannot be undone. Your original file stays unchanged.", "Không thể hoàn tác thao tác này. Tệp gốc của bạn giữ nguyên."),
    // The WPS layout (NX-UI.9 – NX-UI.11). "More tabs": the Nexus apps say "thẻ" for a tab.
    ("Saving…", "Đang lưu…"),
    ("More options", "Tùy chọn khác"),
    ("More commands", "Thêm lệnh"),
    ("More tabs", "Thêm thẻ"),
    ("Indent Left", "Thụt lề trái"),
    ("Indent Right", "Thụt lề phải"),
    ("Spacing Before", "Khoảng cách trước"),
    ("Spacing After", "Khoảng cách sau"),
    // QC sweep 2026-10-26 (nx/qc-doc-1): no Microsoft product name for the margins preset
    // (QC-DOC-05), Vietnamese theme and cover names (QC-DOC-06), Auto orientation (QC-DOC-08).
    ("Office 2003 Default", "Cổ điển"),
    ("Studio cover", "Bìa đơn giản"),
    ("Craft", "Cơ bản"),
    ("Studio", "Xưởng vẽ"),
    ("Atelier", "Xưởng thủ công"),
    ("Darkroom", "Phòng tối"),
    ("Gallery", "Phòng tranh"),
    ("Sketchbook", "Sổ phác thảo"),
    ("Auto orientation", "Hướng tự động"),
    // Upstream sync 2026-11-05: interface text upstream added whose Vietnamese craft-i18n
    // (9d6d54d6) doesn't have yet. Drop a row once craft-i18n has it.
    (
        "Booklets: duplex on the short edge. Blank pages are added at the end.",
        "Sách gấp: in hai mặt, lật theo cạnh ngắn. Trang trống được thêm vào cuối.",
    ),
    ("Couldn't get the list of languages: {error}", "Không lấy được danh sách ngôn ngữ: {error}"),
    ("Getting the list of languages…", "Đang lấy danh sách ngôn ngữ…"),
    ("Install ({size})", "Cài đặt ({size})"),
    ("Installing turns on downloading of fonts and Language packs from GitHub.", "Cài đặt sẽ bật tải phông chữ và gói ngôn ngữ từ GitHub."),
    ("Inverse", "Đảo màu"),
    ("Next sheet", "Tờ tiếp theo"),
    ("Not installed — shown as", "Chưa cài — hiển thị bằng"),
    ("Pages per sheet", "Số trang mỗi tờ"),
    ("Previous sheet", "Tờ trước"),
    ("Repeated word", "Từ bị lặp"),
    ("Sepia", "Nâu đỏ"),
    ("Set the colors in the Text Pane to use custom colors.", "Đặt màu trong Ngăn văn bản để dùng màu tùy chỉnh."),
    ("Shape color", "Màu hình"),
    ("Sheet {page} of {pages}", "Tờ {page} trên {pages}"),
    ("Shown in substitute fonts. Click for details.", "Đang hiển thị bằng phông chữ thay thế. Bấm để xem chi tiết."),
    ("Style Color", "Màu theo kiểu"),
    ("{language} proofing isn't installed.", "Chưa cài hiệu đính cho {language}."),
    ("Emphasis Mark", "Dấu nhấn mạnh"),
    ("Flat OpenDocument Text (*.fodt)", "Tệp văn bản OpenDocument phẳng (*.fodt)"),
    ("Item Color", "Màu mục"),
    ("Missing Fonts", "Phông chữ bị thiếu"),
    ("OpenDocument Text Template (*.ott)", "Mẫu văn bản OpenDocument (*.ott)"),
    (
        "{font} isn't installed on this computer, so its text is shown in {shown}. Line breaks and page count can differ from where the document was made. If you have the font file, add it with Add Font… at the end of this list.",
        "{font} chưa được cài trên máy này nên chữ dùng phông này được hiển thị bằng {shown}. Ngắt dòng và số trang có thể khác với máy đã tạo tài liệu. Nếu có tệp phông chữ, hãy thêm bằng Thêm phông chữ… ở cuối danh sách này.",
    ),
    // Upstream sync 2026-11-12: interface text upstream added whose Vietnamese craft-i18n
    // (1e515422) doesn't have yet. Drop a row once craft-i18n has it.
    ("Applies the next time WordCraft starts.", "Có hiệu lực từ lần khởi động Nexus Docs tiếp theo."),
    ("Cancel printing", "Hủy in"),
    (
        "Cancellation could not be confirmed here. The printer driver may still be processing the job. If it appears in the system's print queue, cancel it there.",
        "Không xác nhận được việc hủy tại đây. Trình điều khiển máy in có thể vẫn đang xử lý lệnh in. Nếu lệnh in còn trong hàng đợi in của hệ thống, hãy hủy ở đó.",
    ),
    ("Column Edge", "Mép cột"),
    ("Could not save the preferences: {error}", "Không lưu được tùy chọn: {error}"),
    ("Default format saved.", "Đã lưu định dạng mặc định."),
    ("Display server:", "Máy chủ hiển thị:"),
    ("Hidden text is not shown unless you display it.", "Chữ ẩn không hiện ra trừ khi bạn bật hiển thị."),
    ("Language data", "Dữ liệu ngôn ngữ"),
    ("No other WordCraft windows are open.", "Không có cửa sổ Nexus Docs nào khác đang mở."),
    ("no other Nexus Docs window is open", "không có cửa sổ Nexus Docs nào khác đang mở"),
    ("only the desktop app has several windows", "chỉ ứng dụng trên máy tính mới có nhiều cửa sổ"),
    ("turn on View Side by Side first", "hãy bật Xem song song trước"),
    ("Paragraph Tools", "Công cụ đoạn văn"),
    ("Paragraph\nTools", "Công cụ\nđoạn văn"),
    ("Printing cancelled. Nothing was sent to the printer.", "Đã hủy in. Chưa có gì được gửi tới máy in."),
    ("Remove from list", "Xóa khỏi danh sách"),
    ("Removed {count} documents from the recent list", "Đã xóa {count} tài liệu khỏi danh sách gần đây"),
    ("Removed {name} from the recent list", "Đã xóa {name} khỏi danh sách gần đây"),
    ("Screen paper color:", "Màu giấy trên màn hình:"),
    ("Status bar count:", "Số đếm trên thanh trạng thái:"),
    ("You can also right-click the count in the status bar to change it.", "Bạn cũng có thể bấm chuột phải vào số đếm trên thanh trạng thái để đổi."),
    ("{chars} characters", "Ký tự: {chars}"),
    ("{selected} of {chars} characters", "Ký tự: {selected} trên {chars}"),
    ("{chars} characters (no spaces)", "Ký tự (không tính khoảng trắng): {chars}"),
    ("{selected} of {chars} characters (no spaces)", "Ký tự (không tính khoảng trắng): {selected} trên {chars}"),
    ("Synchronous Scrolling", "Cuộn đồng bộ"),
    ("View Side by Side", "Xem song song"),
    ("Type a size in any unit, such as 3 cm or 300 px.", "Nhập kích thước theo đơn vị bất kỳ, ví dụ 3 cm hoặc 300 px."),
    ("Update automatically", "Tự động cập nhật"),
    (
        "Updates are off in this window: WordCraft was started with another program's AppImage settings. Start WordCraft from its own menu entry to update it.",
        "Cập nhật bị tắt trong cửa sổ này: Nexus Docs được khởi động với thiết lập AppImage của chương trình khác. Hãy mở Nexus Docs từ mục menu riêng để cập nhật.",
    ),
    ("Warm cream", "Kem ấm"),
    // Home › Paragraph Tools (#5043) and the rest the i18n audit finds untranslated.
    ("Add Blank Paragraphs Between", "Chèn đoạn trống giữa các đoạn"),
    ("Insert Blank Paragraphs Between", "Chèn đoạn trống giữa các đoạn"),
    ("Convert Indents to Spaces", "Đổi thụt lề thành khoảng trắng"),
    ("Convert Line Breaks to Paragraphs", "Đổi ngắt dòng thành đoạn"),
    ("Convert Spaces to Indentation", "Đổi khoảng trắng thành thụt lề"),
    ("Delete Blank Paragraphs", "Xóa đoạn trống"),
    ("Delete Blank Paragraphs in the Whole Document", "Xóa đoạn trống trong toàn tài liệu"),
    ("Indent Leading Spaces", "Đổi khoảng trắng đầu dòng thành thụt lề"),
    ("Indents to Leading Spaces", "Đổi thụt lề thành khoảng trắng đầu dòng"),
    ("Join Lines", "Nối dòng"),
    ("Remove Extra Spaces", "Xóa khoảng trắng thừa"),
    ("Remove Extra Spaces in the Whole Document", "Xóa khoảng trắng thừa trong toàn tài liệu"),
    ("Remove Leading Spaces", "Xóa khoảng trắng đầu dòng"),
    ("Remove Leading Spaces in the Whole Document", "Xóa khoảng trắng đầu dòng trong toàn tài liệu"),
    ("Remove Line Breaks", "Xóa ngắt dòng"),
    ("Separate Paragraphs", "Tách đoạn"),
    ("Split Lines into Paragraphs", "Tách dòng thành đoạn"),
    ("Delete Previous Sentence", "Xóa câu trước"),
    ("Document background", "Nền tài liệu"),
    ("Linux display server", "Máy chủ hiển thị Linux"),
    ("Screen Paper Color", "Màu giấy trên màn hình"),
    (
        "Screen only. Document backgrounds, printing and exports keep their colours. Dark page and explicit Read Mode colours take precedence.",
        "Chỉ trên màn hình. Nền tài liệu, bản in và tệp xuất giữ màu của chúng. Trang tối và màu Chế độ đọc đặt riêng được ưu tiên.",
    ),
    ("Select Canvas Member", "Chọn thành phần trong khung vẽ"),
    ("Status bar", "Thanh trạng thái"),
    ("Strict Export Report", "Báo cáo xuất nghiêm ngặt"),
    ("a shape inside a drawing canvas is placed by the canvas", "hình nằm trong khung vẽ do khung vẽ đặt vị trí"),
    // Engine reasons Nexus names at the source (so craft-i18n's key no longer matches).
    (
        "this diagram was made in another program: Nexus Docs shows it but can't edit it",
        "Sơ đồ này được tạo bằng chương trình khác: Nexus Docs hiển thị được nhưng không sửa được",
    ),
    (
        "this chart was made in another program: Nexus Docs shows it but can't edit it",
        "biểu đồ này được tạo bằng chương trình khác: Nexus Docs hiển thị được nhưng không sửa được",
    ),
    // Upstream sync 2026-11-12 (0.18.1), second pass: every `tl!` string of the editor that neither
    // craft-i18n's Vietnamese (1e515422) nor this overlay had. Drop a row once craft-i18n has it.
    ("*Bold* and _italic_ as real formatting", "*Đậm* và _nghiêng_ thành định dạng thật"),
    ("Add a period with double-space", "Thêm dấu chấm khi gõ hai dấu cách"),
    ("Add to AutoCorrect", "Thêm vào Tự động sửa"),
    ("Advanced Properties…", "Thuộc tính nâng cao…"),
    ("AutoCorrect Options…", "Tùy chọn tự động sửa…"),
    ("Automatically add words to list (First Letter)", "Tự động thêm từ vào danh sách (Viết hoa chữ cái đầu)"),
    ("Automatically add words to list (INitial CAps)", "Tự động thêm từ vào danh sách (Hai chữ hoa đầu)"),
    ("Bookmarks", "Dấu trang"),
    ("Built-in Heading styles", "Kiểu tiêu đề có sẵn"),
    ("Change to:", "Đổi thành:"),
    ("Change…", "Đổi…"),
    ("Check for Updates", "Kiểm tra bản cập nhật"),
    // QC 2026-12-24. Help's button (its key has the line break); the ribbon draws it without
    // the "…" (`nexus_vi::ribbon_face`).
    ("Check for\nUpdates…", "Kiểm tra\nbản cập nhật…"),
    // The Proofing pane's link once the check is done.
    ("Check Again", "Soát lại"),
    // Find and Replace: off, "nguyen" also finds "Nguyễn".
    ("Match diacritics", "Phân biệt dấu"),
    ("{count} matches", "{count} kết quả"),
    // The Font dialog's sample: Vietnamese letters with their marks, to judge a font by.
    ("AaBbYyZz", "AaBbCc Ăn Ở Đường"),
    // The app's own file browser, on a system with no file chooser portal to install.
    (
        "The system file dialog isn't available, so WordCraft shows its own.",
        "Hộp thoại tệp của hệ thống không khả dụng, nên Nexus Docs hiển thị hộp thoại riêng.",
    ),
    ("Clear all", "Xóa tất cả"),
    ("Corporate Author", "Tác giả là tổ chức"),
    ("Couldn't install: {error}", "Không cài được: {error}"),
    ("Couldn't remove: {error}", "Không gỡ được: {error}"),
    (
        "Couldn't save {name}, so it is still open and nothing was lost: {error}",
        "Không lưu được {name} nên tài liệu vẫn đang mở và không mất gì: {error}",
    ),
    ("Couldn't turn on downloading: {error}", "Không bật được tải xuống: {error}"),
    (
        "Crop on the page works on unturned pictures: set Rotation to 0° first, or use the crop boxes",
        "Cắt ngay trên trang chỉ dùng được với ảnh chưa xoay: hãy đặt Xoay về 0° trước, hoặc nhập số đo cắt trong các ô",
    ),
    ("Current Document", "Tài liệu hiện tại"),
    ("Dock Left", "Neo bên trái"),
    ("Dock Right", "Neo bên phải"),
    ("File type", "Loại tệp"),
    ("Float", "Thả nổi"),
    ("Folder path", "Đường dẫn thư mục"),
    ("Get the list of languages again", "Lấy lại danh sách ngôn ngữ"),
    ("Imported 1 source", "Đã nhập 1 nguồn"),
    ("Imported {n} sources", "Đã nhập {n} nguồn"),
    ("Install", "Cài đặt"),
    ("Installed", "Đã cài đặt"),
    ("Installing… {percent}%", "Đang cài… {percent}%"),
    ("Language packs aren't available in the browser.", "Gói ngôn ngữ không khả dụng trong trình duyệt."),
    ("Language packs come from a test source: {source}", "Gói ngôn ngữ đang được lấy từ nguồn thử nghiệm: {source}"),
    (
        "Language packs need the font store folder, and there is none on this computer.",
        "Gói ngôn ngữ cần thư mục kho phông chữ, nhưng máy này không có.",
    ),
    ("Licence: {licence}. Source: {source}", "Giấy phép: {licence}. Nguồn: {source}"),
    ("Macro name:", "Tên macro:"),
    ("Move Pane: {title}", "Di chuyển ngăn: {title}"),
    ("No new sources in that file", "Tệp đó không có nguồn nào mới"),
    ("Not in Dictionary", "Không có trong từ điển"),
    ("Nothing of this type in the document.", "Tài liệu không có mục nào thuộc loại này."),
    ("Only text properties can be changed.", "Chỉ đổi được thuộc tính dạng văn bản."),
    (
        "Only you can turn on downloading: click the button yourself. Agents can install once it is on.",
        "Chỉ bạn mới bật được tải xuống: hãy tự bấm nút. Sau khi bật, các tác tử mới cài được.",
    ),
    ("Page color", "Màu nền trang"),
    ("Pages in the range", "Các trang trong phạm vi"),
    ("Pane Options", "Tùy chọn ngăn"),
    ("Property names are 1–{max} characters.", "Tên thuộc tính dài từ 1 đến {max} ký tự."),
    ("Property values are at most {max} bytes.", "Giá trị thuộc tính dài tối đa {max} byte."),
    ("Reading Layout", "Bố cục đọc"),
    ("Record…", "Ghi macro…"),
    ("Resize Pane", "Đổi kích thước ngăn"),
    ("Run", "Chạy"),
    ("Scale to paper size", "Co giãn theo khổ giấy"),
    ("Select a place in this document:", "Chọn một vị trí trong tài liệu này:"),
    ("Select a property to change.", "Chọn một thuộc tính để đổi."),
    ("Set left- and first-indent with tabs and backspaces", "Đặt thụt lề trái và thụt dòng đầu bằng phím Tab và Backspace"),
    ("Spanish (Latin America)", "Tiếng Tây Ban Nha (Mỹ Latinh)"),
    ("Spanish (Uruguay)", "Tiếng Tây Ban Nha (Uruguay)"),
    ("Stop Recording", "Dừng ghi"),
    ("Suggestions", "Gợi ý"),
    ("Text Size", "Cỡ chữ"),
    (
        "Text properties only: Word's number, date and yes-no types aren't offered.",
        "Chỉ có thuộc tính dạng văn bản: chưa có các loại số, ngày và có/không.",
    ),
    ("The document or selection changed. Check again to continue.", "Tài liệu hoặc vùng chọn đã thay đổi. Hãy kiểm tra lại để tiếp tục."),
    ("The number must be a divisor of {max}.", "Số này phải là ước số của {max}."),
    (
        "The spelling and hyphenation data WordCraft uses, and their licences.",
        "Dữ liệu chính tả và ngắt từ mà Nexus Docs dùng, cùng giấy phép của chúng.",
    ),
    (
        "The spelling dictionary for {language} couldn't be read, so it isn't checked. File: {file}. Reason: {reason}",
        "Không đọc được từ điển chính tả {language} nên ngôn ngữ này không được kiểm tra. Tệp: {file}. Lý do: {reason}",
    ),
    ("There are no macros yet. Record one to add it here.", "Chưa có macro nào. Hãy ghi một macro để thêm vào đây."),
    ("This document has no custom properties.", "Tài liệu này chưa có thuộc tính tùy chỉnh nào."),
    ("Top of the Document", "Đầu tài liệu"),
    ("Update check is not supported in the web browser.", "Không kiểm tra được bản cập nhật trong trình duyệt."),
    ("View and edit the document's custom properties.", "Xem và sửa các thuộc tính tùy chỉnh của tài liệu."),
    ("{field}, record {n}", "{field}, bản ghi {n}"),
    ("{language} (dictionary unreadable)", "{language} (không đọc được từ điển)"),
    ("{language}: {file} (unreadable: {reason})", "{language}: {file} (không đọc được: {reason})"),
    ("{n} KB", "{n} KB"),
    ("{n} MB", "{n} MB"),
    ("{paper}   {width} × {height}", "{paper}   {width} × {height}"),
    // Counts (`tn`): keyed `one|other` like craft-i18n's `@plural` rows; Vietnamese has one form.
    ("{n} font not installed|{n} fonts not installed", "{n} phông chữ chưa cài"),
    ("…and {n} more|…and {n} more", "…và {n} phông chữ khác"),
    // Upstream sync 2026-11-14: Markdown Source view, scroll speeds, Fit One Page — interface
    // text craft-i18n's Vietnamese (1e51542) doesn't have yet.
    (
        "Saved. Edits in the formatted view meant writing the Markdown out again, so its own layout wasn't kept.",
        "Đã lưu. Vì có sửa trong chế độ xem định dạng nên Markdown được ghi lại từ đầu; bố cục riêng của tệp không được giữ.",
    ),
    (
        "This document has content Markdown can't hold. Changing the text here removes it; one Undo afterwards brings it back.",
        "Tài liệu này có nội dung Markdown không giữ được. Sửa văn bản ở đây sẽ bỏ nội dung đó; Hoàn tác một lần ngay sau đó sẽ lấy lại.",
    ),
    ("Markdown Source", "Mã nguồn Markdown"),
    ("Markdown Source takes up to 2 MB of text", "Mã nguồn Markdown nhận tối đa 2 MB văn bản"),
    ("Nothing to undo", "Không có gì để hoàn tác"),
    ("Nothing to redo", "Không có gì để làm lại"),
    ("Mouse wheel scroll speed:", "Tốc độ cuộn bằng con lăn chuột:"),
    ("Touchpad scroll speed:", "Tốc độ cuộn bằng bàn di chuột:"),
    ("On X11, the touchpad follows the mouse wheel speed.", "Trên X11, bàn di chuột theo tốc độ của con lăn chuột."),
    ("Fit\nOne Page", "Vừa\nmột trang"),
    // NexusOffice 2026-12 (fix/vi-errors). Errors and statuses shown through `nexus_errors` (status bar, dialogs, File pages): the
    // engine's English as the key. Fallbacks and system errors first.
    ("Couldn't complete that ({error})", "Không thực hiện được thao tác này ({error})"),
    ("Not available right now ({reason})", "Hiện không khả dụng ({reason})"),
    ("{reason} (system error {code})", "{reason} (mã lỗi hệ thống {code})"),
    ("System error: {error}", "Lỗi hệ thống: {error}"),
    ("the file can't be found", "không tìm thấy tệp"),
    ("the folder can't be found", "không tìm thấy thư mục"),
    ("the file or folder can't be found", "không tìm thấy tệp hoặc thư mục"),
    ("access is denied", "không có quyền truy cập"),
    ("the disk is write-protected", "ổ đĩa đang được chống ghi"),
    ("the file is being used by another program", "tệp đang được một chương trình khác sử dụng"),
    ("a file with that name already exists", "đã có một tệp trùng tên"),
    ("the disk is full", "ổ đĩa đã đầy"),
    ("the file name isn't valid", "tên tệp không hợp lệ"),
    ("the file name or path is too long", "tên tệp hoặc đường dẫn quá dài"),
    ("the operation isn't permitted", "thao tác này không được phép"),
    ("it is a folder, not a file", "đây là thư mục, không phải tệp"),
    ("the disk is read-only", "ổ đĩa chỉ cho đọc"),
    // NexusOffice 2026-12 (fix/vi-errors). Templates (`nexus_errors::PATTERNS`).
    ("All done. We made {n} replacements.", "Đã xong. Đã thay {n} chỗ."),
    ("the Find what text is longer than {n} characters", "nội dung ô Tìm gì dài quá {n} ký tự"),
    ("counts go up to {n}", "số lần lặp tối đa là {n}"),
    ("[{range}] is not in ascending order", "[{range}] không theo thứ tự tăng dần"),
    ("no bookmark `{name}`", "không có dấu trang “{name}”"),
    ("`{text}` not found", "không tìm thấy “{text}”"),
    ("a style named `{name}` already exists", "đã có kiểu tên “{name}”"),
    ("`{name}` is a built-in style and can't be deleted", "“{name}” là kiểu có sẵn, không xóa được"),
    ("`{name}` is a built-in style and can't be renamed", "“{name}” là kiểu có sẵn, không đổi tên được"),
    ("`{name}` is a built-in table style and can't be deleted", "“{name}” là kiểu bảng có sẵn, không xóa được"),
    ("`{name}` can't be updated to match the selection", "không cập nhật được kiểu “{name}” theo vùng chọn"),
    ("the style {name} is locked in this document", "kiểu {name} bị khóa trong tài liệu này"),
    ("page {n} doesn't exist; the document has {total} pages", "không có trang {n}; tài liệu chỉ có {total} trang"),
    ("page {n} doesn't exist; the document has {total} page", "không có trang {n}; tài liệu chỉ có {total} trang"),
    ("`{item}` isn't a page or a range like 2-4", "“{item}” không phải số trang hay khoảng trang (ví dụ 2-4)"),
    ("`{item}` runs backwards", "khoảng trang “{item}” bị ngược (số đầu lớn hơn số cuối)"),
    (
        "the printer is not available: {name} (reopen Print to refresh the list)",
        "máy in {name} không sẵn sàng (mở lại trang In để làm mới danh sách)",
    ),
    ("the print job could not be written: {error}", "không ghi được lệnh in: {error}"),
    ("not a document Nexus Docs can open ({detail})", "Nexus Docs không mở được tài liệu này ({detail})"),
    ("unsupported format `.{ext}` (not a document or text file)", "định dạng .{ext} không được hỗ trợ (không phải tài liệu hay tệp văn bản)"),
    ("can't save as `.{ext}`", "không lưu được dưới dạng .{ext}"),
    (
        "`{name}` was changed or removed by another program after it was opened or saved here",
        "{name} đã bị chương trình khác sửa hoặc xóa sau khi được mở hoặc lưu ở đây",
    ),
    (
        "`{name}` can't keep the document's password: only Word documents (.docx, .docm, .dotx, .dotm) and OpenDocument text files (.odt, .ott) can be saved with one. Remove the password (Encrypt with Password) or export a copy",
        "{name} không giữ được mật khẩu của tài liệu: chỉ tệp Word (.docx, .docm, .dotx, .dotm) và tệp văn bản OpenDocument (.odt, .ott) lưu được kèm mật khẩu. Hãy gỡ mật khẩu (Mã hóa bằng mật khẩu) hoặc xuất một bản sao",
    ),
    ("not a valid zip package: {detail}", "tệp bị hỏng hoặc không phải tệp Word hợp lệ ({detail})"),
    ("missing part: {detail}", "tệp bị hỏng, thiếu phần {detail}"),
    ("malformed XML: {detail}", "tệp bị hỏng, nội dung XML sai ({detail})"),
    ("not a Word document: {detail}", "không phải tài liệu Word ({detail})"),
    ("limit exceeded: {detail}", "tệp vượt quá giới hạn cho phép ({detail})"),
    ("encrypted document: {detail}", "tài liệu được mã hóa ({detail})"),
    ("Could not rename document: {error}", "Không đổi tên được tài liệu: {error}"),
    (
        "{error}. Nexus Docs can't create files in this folder. Use Save As to save the document in another folder, or get write access to this folder, then save again.",
        "{error}. Nexus Docs không tạo được tệp trong thư mục này. Hãy dùng Lưu thành để lưu vào thư mục khác, hoặc xin quyền ghi vào thư mục này rồi lưu lại.",
    ),
    (
        "{error}. This folder doesn't let Nexus Docs create the temporary file a safe save needs, so the existing file was left unchanged. Use Save As to save the document in another folder, or get write access to this folder, then save again.",
        "{error}. Thư mục này không cho Nexus Docs tạo tệp tạm cần cho việc lưu an toàn nên tệp hiện có được giữ nguyên. Hãy dùng Lưu thành để lưu vào thư mục khác, hoặc xin quyền ghi vào thư mục này rồi lưu lại.",
    ),
    (
        "{error}. Nexus Docs can't create files in this folder. Use Save As to save the document in another folder, or allow Nexus Docs to use this folder in System Settings › Privacy & Security › Files and Folders, then save again.",
        "{error}. Nexus Docs không tạo được tệp trong thư mục này. Hãy dùng Lưu thành để lưu vào thư mục khác, hoặc cho phép Nexus Docs dùng thư mục này trong System Settings › Privacy & Security › Files and Folders rồi lưu lại.",
    ),
    (
        "{error}. This folder doesn't let Nexus Docs create the temporary file a safe save needs, so the existing file was left unchanged. Use Save As to save the document in another folder, or allow Nexus Docs to use this folder in System Settings › Privacy & Security › Files and Folders, then save again.",
        "{error}. Thư mục này không cho Nexus Docs tạo tệp tạm cần cho việc lưu an toàn nên tệp hiện có được giữ nguyên. Hãy dùng Lưu thành để lưu vào thư mục khác, hoặc cho phép Nexus Docs dùng thư mục này trong System Settings › Privacy & Security › Files and Folders rồi lưu lại.",
    ),
    (
        "{error}. The network share removed the old file and did not take the new one. A complete copy of the document was kept at `{path}`",
        "{error}. Ổ mạng đã xóa tệp cũ nhưng không nhận tệp mới. Bản đầy đủ của tài liệu được giữ ở {path}",
    ),
    ("{error}; removing the incomplete new file also failed ({detail})", "{error}; xóa tệp mới đang dở cũng không được ({detail})"),
    ("recovery copy is in use or cannot be locked: {error}", "bản khôi phục đang được dùng hoặc không khóa được: {error}"),
    (
        "nothing on the clipboard can be pasted here (it holds {list})",
        "không có nội dung nào trong bảng tạm dán được vào đây (bảng tạm đang chứa: {list})",
    ),
    ("the clipboard picture is too large to paste ({width} × {height} pixels)", "ảnh trong bảng tạm quá lớn để dán ({width} × {height} pixel)"),
    ("the picture on the clipboard couldn't be read: {why}", "không đọc được ảnh trong bảng tạm: {why}"),
    ("the picture is too large to copy ({width} × {height} pixels)", "ảnh quá lớn để sao chép ({width} × {height} pixel)"),
    ("{path} is not a regular file", "{path} không phải là tệp thông thường"),
    ("{path} is larger than 200 MB", "{path} lớn hơn 200 MB"),
    ("can't decode the picture: {error}", "không giải mã được ảnh: {error}"),
    ("Added {families} ({warning})", "Đã thêm phông {families} ({warning})"),
    ("Added {families}", "Đã thêm phông {families}"),
    ("Removed {family}", "Đã gỡ phông {family}"),
    ("Not installed: {fonts} and {n} more", "Chưa cài: {fonts} và {n} phông khác"),
    ("Not installed: {fonts}", "Chưa cài: {fonts}"),
    ("the font file is larger than {n} MB", "tệp phông lớn hơn {n} MB"),
    (
        "Document fitted to {n} page (font: -{pt} pt, spacing: {percent}%).",
        "Đã thu tài liệu còn {n} trang (cỡ chữ giảm {pt} pt, giãn cách {percent}%).",
    ),
    (
        "Document fitted to {n} pages (font: -{pt} pt, spacing: {percent}%).",
        "Đã thu tài liệu còn {n} trang (cỡ chữ giảm {pt} pt, giãn cách {percent}%).",
    ),
    ("Document fitted to {n} page (spacing: {percent}%).", "Đã thu tài liệu còn {n} trang (giãn cách {percent}%)."),
    ("Document fitted to {n} pages (spacing: {percent}%).", "Đã thu tài liệu còn {n} trang (giãn cách {percent}%)."),
    ("a table can't have more than {n} columns", "bảng không thể có quá {n} cột"),
    ("a table can have at most {n} rows", "bảng có tối đa {n} hàng"),
    ("can't split into {n} rows: the table would get too many rows", "không tách được thành {n} hàng: bảng sẽ có quá nhiều hàng"),
    // NexusOffice 2026-12 (fix/vi-errors). Errors and statuses shown whole.
    ("no matches", "không tìm thấy kết quả nào"),
    ("nothing to repeat", "chưa có thao tác nào để lặp lại"),
    ("no formatting copied", "chưa sao chép định dạng nào"),
    ("the clipboard is empty", "bảng tạm đang trống"),
    ("`text` (string) is required", "hãy nhập nội dung cần tìm"),
    ("a [ needs a closing ]", "thiếu dấu ] đóng"),
    ("back-references (\\1) work in Replace with, not in Find what", "tham chiếu ngược (\\1) chỉ dùng trong ô Thay bằng, không dùng trong ô Tìm gì"),
    ("[ ] needs at least one character", "[ ] cần ít nhất một ký tự"),
    ("type the pages to print, like 1-3, 5", "nhập các trang cần in, ví dụ 1-3, 5"),
    ("the page range is too long", "khoảng trang quá dài"),
    ("the document has no pages", "tài liệu không có trang nào"),
    ("`-` isn't a page or a range like 2-4", "“-” không phải số trang hay khoảng trang (ví dụ 2-4)"),
    ("no pages to print with these settings", "không có trang nào để in với thiết lập này"),
    ("there is no default printer; choose a printer", "chưa có máy in mặc định, hãy chọn một máy in"),
    ("the print-ready PDF has no pages", "tệp PDF để in không có trang nào"),
    ("the selected pages and copies exceed the print-job page limit", "số trang nhân số bản vượt quá giới hạn của một lệnh in"),
    ("Select an available printer in File > Print before submitting.", "Hãy chọn một máy in đang sẵn sàng ở Tệp > In trước khi in."),
    ("A print job is already being submitted.", "Đang gửi một lệnh in khác."),
    ("no print job is being submitted", "không có lệnh in nào đang được gửi"),
    (
        "Enter a valid document name (up to 200 characters, without path separators).",
        "Tên tài liệu không hợp lệ: tối đa 200 ký tự, không chứa các ký tự / \\ : * ? \" < > |.",
    ),
    ("`name` must not be blank", "tên không được để trống"),
    ("the document is protected (read only)", "tài liệu đang được bảo vệ (chỉ đọc)"),
    ("only comments are allowed in this document", "tài liệu này chỉ cho thêm nhận xét"),
    ("changes to this document are tracked", "mọi thay đổi trong tài liệu này đều được theo dõi"),
    ("only the editable regions of this protected document can change", "chỉ được sửa trong các vùng cho phép của tài liệu được bảo vệ này"),
    ("formatting is limited to the document's styles", "chỉ được định dạng bằng các kiểu có sẵn trong tài liệu"),
    ("the password is incorrect", "mật khẩu không đúng"),
    ("type the document's password to stop protection", "hãy nhập mật khẩu của tài liệu để ngừng bảo vệ"),
    ("stop protection before inserting a content control", "hãy ngừng bảo vệ trước khi chèn điều khiển nội dung"),
    ("stop protection before removing a content control", "hãy ngừng bảo vệ trước khi gỡ điều khiển nội dung"),
    ("stop protection before changing a content control's properties", "hãy ngừng bảo vệ trước khi sửa thuộc tính của điều khiển nội dung"),
    ("stop protection before changing a content control's locks", "hãy ngừng bảo vệ trước khi đổi khóa của điều khiển nội dung"),
    ("stop protection before changing the user name", "hãy ngừng bảo vệ trước khi đổi tên người dùng"),
    ("stop protection before restoring a version", "hãy ngừng bảo vệ trước khi khôi phục một phiên bản"),
    ("stop protection before changing the document's properties", "hãy ngừng bảo vệ trước khi sửa thuộc tính tài liệu"),
    ("stop protection before changing the privacy options", "hãy ngừng bảo vệ trước khi đổi tùy chọn quyền riêng tư"),
    ("stop protection before removing content with the inspector", "hãy ngừng bảo vệ trước khi gỡ nội dung bằng công cụ kiểm tra"),
    ("the document is protected: stop protection first", "tài liệu đang được bảo vệ: hãy ngừng bảo vệ trước"),
    ("the document is protected with a password: stop protection first", "tài liệu được bảo vệ bằng mật khẩu: hãy ngừng bảo vệ trước"),
    ("This content control can't be deleted.", "Không xóa được điều khiển nội dung này."),
    ("The contents of this content control can't be edited.", "Không sửa được nội dung của điều khiển nội dung này."),
    ("use Stop Protection to lift the document's protection", "hãy dùng Ngừng bảo vệ để gỡ bảo vệ tài liệu"),
    ("already at the top", "đã ở trên cùng"),
    ("already at the bottom", "đã ở dưới cùng"),
    ("paragraphs don't move across a section break", "không thể chuyển đoạn văn qua dấu ngắt phần"),
    ("a table is in the way", "vướng một bảng"),
    (
        "select paragraphs in one place (not across table cells) to move them",
        "hãy chọn các đoạn ở cùng một chỗ (không trải qua nhiều ô bảng) để di chuyển",
    ),
    ("nothing to promote", "không có gì để nâng cấp"),
    ("no paragraph at the selection", "không có đoạn văn tại vùng chọn"),
    ("no paragraphs selected", "chưa chọn đoạn văn nào"),
    ("not in a list", "không nằm trong danh sách"),
    ("not in a numbered list", "không nằm trong danh sách đánh số"),
    ("the Spike is empty", "Bộ gom đang trống"),
    ("nothing selected to delete", "chưa chọn gì để xóa"),
    ("not a supported image (PNG, JPEG, GIF, WebP, BMP, WMF, EMF)", "không phải ảnh được hỗ trợ (PNG, JPEG, GIF, WebP, BMP, WMF, EMF)"),
    ("image is larger than 200 MB", "ảnh lớn hơn 200 MB"),
    ("picture is too large to edit", "ảnh quá lớn để chỉnh sửa"),
    ("the clipboard picture is empty", "ảnh trong bảng tạm trống"),
    ("the clipboard picture is too large to paste", "ảnh trong bảng tạm quá lớn để dán"),
    ("the clipboard picture is damaged", "ảnh trong bảng tạm bị hỏng"),
    ("the clipboard picture is damaged (its size doesn't match its pixels)", "ảnh trong bảng tạm bị hỏng (kích thước không khớp với điểm ảnh)"),
    ("the clipboard picture is larger than 200 MB", "ảnh trong bảng tạm lớn hơn 200 MB"),
    ("the picture file is larger than 200 MB", "tệp ảnh lớn hơn 200 MB"),
    ("unsupported or unreadable picture", "ảnh không được hỗ trợ hoặc không đọc được"),
    ("not a document or text file Nexus Docs can open", "không phải tài liệu hoặc tệp văn bản mà Nexus Docs mở được"),
    ("can't open web pages", "không mở được trang web"),
    ("can't open web archives", "không mở được tệp lưu trữ trang web"),
    ("not a file", "không phải là tệp"),
    ("file is larger than 2 GB", "tệp lớn hơn 2 GB"),
    ("could not be read as a file", "không đọc được tệp"),
    ("this document is protected with a password", "tài liệu này được bảo vệ bằng mật khẩu"),
    ("not a Word XML document", "không phải tài liệu Word XML"),
    ("save destination needs a file name", "cần đặt tên tệp để lưu"),
    ("The document already fits on one page.", "Tài liệu đã vừa một trang."),
    ("Unable to shrink document further without reducing text beyond readability limits.", "Không thu nhỏ thêm được mà chữ vẫn dễ đọc."),
    (
        "Unable to fit document to one page: explicit page or section breaks prevent page reduction.",
        "Không thu tài liệu vào một trang được: các dấu ngắt trang hoặc ngắt phần ngăn việc giảm số trang.",
    ),
    (
        "Unable to fit document to one page: content on the final page exceeds limits for aesthetic page reduction.",
        "Không thu tài liệu vào một trang được: trang cuối còn quá nhiều nội dung để thu gọn mà vẫn đẹp.",
    ),
    (
        "Unable to fit document to one page: no permitted typography adjustment could remove a page.",
        "Không thu tài liệu vào một trang được: không có điều chỉnh chữ nào được phép giúp bớt một trang.",
    ),
    (
        "the document tracks formatting changes: Fit One Page cannot record its style changes as formatting revisions",
        "tài liệu đang theo dõi thay đổi định dạng: Vừa một trang không ghi được thay đổi kiểu thành bản sửa định dạng",
    ),
    ("there's no table there", "không có bảng ở đó"),
    ("no table", "không có bảng"),
    ("not in a table", "không nằm trong bảng"),
    ("select paragraphs to convert", "hãy chọn các đoạn văn cần chuyển"),
    ("select only paragraphs to convert", "chỉ chọn các đoạn văn cần chuyển"),
    ("the line doesn't cross a table cell", "đường kẻ không cắt qua ô nào"),
    ("draw the line within one row", "hãy kẻ trong một hàng"),
    ("there's already a border there", "ở đó đã có đường viền"),
    ("those cells are already merged", "các ô đó đã được phối"),
    ("a table can have at most 63 columns", "bảng có tối đa 63 cột"),
    (
        "Some recovery files could not be read. Earlier valid copies are listed when available.",
        "Không đọc được một số tệp khôi phục. Các bản hợp lệ trước đó (nếu có) vẫn được liệt kê.",
    ),
    ("Recovery cancelled: the document changed while the copy was loading.", "Đã hủy khôi phục: tài liệu thay đổi trong lúc đang tải bản sao."),
    ("recovery worker is unavailable", "trình khôi phục chưa sẵn sàng"),
    ("recovery is busy; try again when it finishes", "đang khôi phục; hãy thử lại khi xong"),
    ("the recovery copy could not be removed", "không xóa được bản khôi phục"),
    ("no such recovery copy", "không có bản khôi phục này"),
    ("there's nothing to read", "không có gì để đọc"),
    ("the document has no fields", "tài liệu không có trường nào"),
    ("there is no field in the selection", "vùng chọn không có trường nào"),
    ("Every font the document shows is installed", "Mọi phông chữ trong tài liệu đều đã được cài"),
    (
        "Fonts that aren't installed are shown in fonts that measure the same: line breaks don't move",
        "Các phông chưa cài được thay bằng phông có cùng kích thước chữ, nên ngắt dòng không đổi",
    ),
    ("Column selection: the arrow keys extend the block, Esc ends it", "Chọn theo cột: phím mũi tên mở rộng khối, Esc để kết thúc"),
    ("Match {index} of {count}", "Kết quả {index}/{count}"),
    ("Couldn't copy the picture: {error}", "Không sao chép được ảnh: {error}"),
    ("Style set: {name}", "Bộ kiểu: {name}"),
    // NexusOffice 2026-12 (fix/vi-errors). Interface text that goes through `tl!` and craft-i18n's Vietnamese (e56d262) doesn't have:
    // the missing-fonts box, dialogs, reasons a command is off, command names.
    ("Get the Missing Fonts", "Tải phông chữ còn thiếu"),
    ("Get the Missing Fonts…", "Tải phông chữ còn thiếu…"),
    ("{n} missing font can be downloaded|{n} missing fonts can be downloaded", "Có thể tải {n} phông chữ còn thiếu"),
    (
        "Text in a missing font is shown in another font, so it may not look as it was written. The downloads are free of charge.",
        "Chữ dùng phông bị thiếu đang hiển thị bằng phông khác nên có thể khác bản gốc. Các phông này được tải miễn phí.",
    ),
    (
        "None of the fonts this document is missing can be downloaded free of charge from their publisher.",
        "Không phông nào còn thiếu trong tài liệu này được nhà phát hành cho tải miễn phí.",
    ),
    ("Shown as {fonts} · {publisher}", "Đang hiển thị bằng {fonts} · {publisher}"),
    ("Its licence limits who may use it: read the terms first.", "Giấy phép của phông này giới hạn người được dùng: hãy đọc điều khoản trước."),
    ("Download from {publisher}", "Tải từ {publisher}"),
    (
        "Fonts come with licence terms. Read the publisher's terms on the download page: following them is up to you.",
        "Phông chữ đi kèm điều khoản giấy phép. Hãy đọc điều khoản của nhà phát hành trên trang tải; bạn chịu trách nhiệm tuân thủ.",
    ),
    ("Then add it to WordCraft", "Sau đó thêm vào Nexus Docs"),
    ("Download the font. If it comes as a .zip file, unpack it.", "Tải phông chữ về. Nếu là tệp .zip thì giải nén."),
    ("Pick the font files:", "Chọn các tệp phông:"),
    (
        "Or install it for every app: select the font files, right-click and choose Install, then restart WordCraft.",
        "Hoặc cài cho mọi ứng dụng: chọn các tệp phông, bấm chuột phải và chọn Install (Cài đặt), rồi mở lại Nexus Docs.",
    ),
    (
        "Or install it for every app: double-click each font file and choose Install in Font Book, then restart WordCraft.",
        "Hoặc cài cho mọi ứng dụng: bấm đúp từng tệp phông và chọn Install trong Font Book, rồi mở lại Nexus Docs.",
    ),
    (
        "Or install it for every app: copy the font files to the .local/share/fonts folder in your home folder, then restart WordCraft.",
        "Hoặc cài cho mọi ứng dụng: chép các tệp phông vào thư mục .local/share/fonts trong thư mục nhà, rồi mở lại Nexus Docs.",
    ),
    ("Don't show this again", "Không hiện lại"),
    ("Tell me when a document's missing fonts can be downloaded", "Báo khi tài liệu có phông thiếu tải được"),
    ("Special:", "Đặc biệt:"),
    ("By:", "Bằng:"),
    ("Bullet character", "Ký tự dấu đầu dòng"),
    ("Symbol…", "Ký hiệu…"),
    ("Mark the whole document as:", "Đánh dấu cả tài liệu là:"),
    ("Apply to the whole document", "Áp dụng cho cả tài liệu"),
    ("Custom Document Properties", "Thuộc tính tùy chỉnh của tài liệu"),
    ("only floating connectors in the body text can be glued", "chỉ đường nối nổi trong thân văn bản mới gắn được"),
    ("leave Markdown Source first", "hãy thoát Mã nguồn Markdown trước"),
    ("only in Markdown Source", "chỉ dùng trong Mã nguồn Markdown"),
    ("only for Markdown (.md) files", "chỉ dùng cho tệp Markdown (.md)"),
    ("not in Read Mode", "không dùng được ở Chế độ đọc"),
    ("not with tracked changes", "không dùng được khi đang theo dõi thay đổi"),
    ("not in a protected document", "không dùng được trong tài liệu được bảo vệ"),
    ("Language packs aren't available in the browser", "Gói ngôn ngữ không khả dụng trong trình duyệt"),
    ("Fit One Page", "Vừa một trang"),
    ("Scale Font Sizes", "Co giãn cỡ chữ"),
    ("Close Document", "Đóng tài liệu"),
    ("Arrange All", "Sắp xếp tất cả"),
    ("Switch Windows", "Chuyển cửa sổ"),
    ("Switch\nWindows", "Chuyển\ncửa sổ"),
    ("Reading Page Color", "Màu trang khi đọc"),
    ("Styles Pane Position", "Vị trí ngăn Kiểu"),
    ("Language Packs", "Gói ngôn ngữ"),
    ("Install Language Pack", "Cài gói ngôn ngữ"),
    ("Remove Language Pack", "Gỡ gói ngôn ngữ"),
    // @@NEXUS_VI_MORE@@
    // QC bấm khắp nơi 14/12 (NexusOffices #200): kiểu tệp khi lưu/xuất, menu Chấp nhận / Từ chối,
    // các lỗi của Kiểm tra khả năng tiếp cận.
    ("Rich Text Format (*.rtf)", "Định dạng văn bản RTF (*.rtf)"),
    ("Accept and Move to Next", "Chấp nhận và tới thay đổi tiếp theo"),
    ("Accept All Changes and Stop Tracking", "Chấp nhận mọi thay đổi và ngừng theo dõi"),
    ("Reject and Move to Next", "Từ chối và tới thay đổi tiếp theo"),
    ("Reject All Changes and Stop Tracking", "Từ chối mọi thay đổi và ngừng theo dõi"),
    ("Document has no title", "Tài liệu chưa có tiêu đề"),
    ("Missing alternative text", "Thiếu văn bản thay thế"),
    ("Chart or diagram has no alternative text", "Biểu đồ hoặc sơ đồ chưa có văn bản thay thế"),
    ("Object isn't in line with text, so its reading order is unclear", "Đối tượng không nằm cùng dòng với chữ nên thứ tự đọc không rõ"),
    ("Table has no alternative text", "Bảng chưa có văn bản thay thế"),
    ("Table has no header row", "Bảng chưa có hàng tiêu đề"),
    ("Table has merged cells, which screen readers can lose track of", "Bảng có ô gộp, trình đọc màn hình có thể đọc lẫn"),
    // Mở tệp .docx hỏng (nexus_repaired.rs).
    ("Damaged File", "Tệp hỏng"),
    ("{name} (Repaired)", "{name} (đã sửa)"),
    ("{name} is damaged. What could be read is open as a new document.", "{name} bị hỏng. Phần đọc được đã mở thành tài liệu mới."),
    ("Nothing seems to be missing.", "Không thấy thiếu phần nào."),
    ("Lost, in whole or in part:", "Đã mất, toàn bộ hoặc một phần:"),
    (
        "The original file is unchanged. Check the document, then save it under a new name.",
        "Tệp gốc vẫn giữ nguyên. Hãy kiểm tra tài liệu rồi lưu với tên mới.",
    ),
    ("Some of the text", "Một phần nội dung chữ"),
    ("Links to pictures, headers and footers", "Liên kết tới hình ảnh, đầu trang và chân trang"),
    ("Bullets and list numbering", "Dấu đầu dòng và số thứ tự danh sách"),
    ("Charts and diagrams", "Biểu đồ và sơ đồ"),
    ("Other parts of the file", "Phần khác của tệp"),
    ("Check File for Damage", "Kiểm tra tệp hỏng"),
];

static MAP: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| ROWS.iter().copied().collect());

/// The Nexus Vietnamese for `key`, if this overlay has it.
pub(super) fn get(key: &str) -> Option<&'static str> {
    MAP.get(key).copied()
}

#[cfg(test)]
mod tests {
    use super::ROWS;

    /// With the Vietnamese catalog embedded, every Nexus row shows in Vietnamese through the
    /// interface lookups (`tl!`, contexts, the catalog-key check) and English stays English: the
    /// strings the nx branches added to the deleted `vi.tsv` still show after upstream moved the
    /// catalogs to craft-i18n.
    #[test]
    fn nexus_rows_show_in_a_vietnamese_interface() {
        use super::super::{Lang, catalogs_embedded, current, has, set_current, t, tc, tr};
        if !catalogs_embedded() {
            return;
        }
        let Some(vi) = Lang::from_code("vi") else { panic!("the Vietnamese catalog is embedded") };
        let before = current();
        set_current(vi);
        for (en, want) in ROWS {
            assert_eq!(tr(vi, en), *want, "{en:?}");
            assert_eq!(t(en), *want, "{en:?} through tl!");
            assert_eq!(tc("no such context", en), *want, "{en:?} with a context without its own row");
            assert!(has(vi, en), "{en:?} counts as translated");
        }
        set_current(Lang::EN);
        // English keeps the key, with the product's name as installed (`brand`).
        for (en, _) in ROWS {
            assert_eq!(t(en), super::super::brand(en), "English keeps {en:?}");
        }
        set_current(before);
        // A row of craft-i18n's own catalog still comes from there.
        assert_eq!(tr(vi, "Close"), "Đóng");
    }

    /// Counts in the status bar's missing-fonts item are Vietnamese, with the number in.
    #[test]
    fn counts_show_in_a_vietnamese_interface() {
        use super::super::{Lang, catalogs_embedded, current, set_current, tn};
        if !catalogs_embedded() {
            return;
        }
        let Some(vi) = Lang::from_code("vi") else { panic!("the Vietnamese catalog is embedded") };
        let before = current();
        set_current(vi);
        // The number comes isolated (LRI…PDI) so a right-to-left sentence can't reorder it.
        let count = |n: u64, one: &str, other: &str| craft_i18n::strip_isolates(&tn(n, one, other));
        assert_eq!(count(1, "{n} font not installed", "{n} fonts not installed"), "1 phông chữ chưa cài");
        assert_eq!(count(3, "{n} font not installed", "{n} fonts not installed"), "3 phông chữ chưa cài");
        assert_eq!(count(5, "…and {n} more", "…and {n} more"), "…và 5 phông chữ khác");
        set_current(Lang::EN);
        assert_eq!(count(3, "{n} font not installed", "{n} fonts not installed"), "3 fonts not installed");
        set_current(before);
    }

    /// Each key once, each translation non-empty and with the key's `{placeholders}`.
    #[test]
    fn rows_are_unique_and_keep_their_placeholders() {
        let mut seen = std::collections::HashSet::new();
        for (en, vi) in ROWS {
            assert!(seen.insert(*en), "{en:?} is listed twice");
            assert!(!vi.trim().is_empty(), "{en:?} has no Vietnamese");
            // Each placeholder at least once (a count row's key has `{n}` in both its forms).
            let holes = |s: &str| {
                let mut v: Vec<String> = s.split('{').skip(1).filter_map(|p| p.split_once('}').map(|(h, _)| h.to_string())).collect();
                v.sort();
                v.dedup();
                v
            };
            assert_eq!(holes(en), holes(vi), "{en:?}: placeholders differ");
            assert_eq!(en.ends_with('…'), vi.ends_with('…'), "{en:?}: a trailing … in one needs one in the other");
        }
    }
}
