//! NexusOffice (W1.3): Vietnamese office templates. Administrative documents laid out the way
//! Decree 30/2020/NĐ-CP (Appendix I) presents them — the issuing body on the left, the national
//! motto on the right, number and date, the kind of document and its summary, the body, then the
//! recipients and the signature block — plus two everyday forms. The wording is our own; places
//! to fill in are `[IN CAPITALS]` or dotted (`…`).
//!
//! Every template opens on A4 with the decree's margins and Times New Roman 13, whatever the
//! computer's region, as `file.new {"template": "vi.…"}`. [`CATALOG`] lists them for the Home
//! gallery and the automation interface (`file.templatesVi`).

use wordcraft_doc::props::{Align, CharProps, LineSpacing};
use wordcraft_doc::{Block, Document, Paragraph, Table, para_block};

/// One template of the gallery.
#[derive(Clone, Copy, Debug)]
pub struct TemplateInfo {
    /// The `file.new` template name.
    pub id: &'static str,
    /// Its name, as the gallery shows it.
    pub name: &'static str,
    /// The gallery group.
    pub group: &'static str,
    /// Words people search for it by, without marks.
    pub keywords: &'static str,
}

const ADMIN: &str = "Văn bản hành chính";
const FORMS: &str = "Đơn từ, biểu mẫu";
const WORK: &str = "Nhân sự, khách hàng";

/// The templates, in gallery order.
pub const CATALOG: [TemplateInfo; 21] = [
    TemplateInfo { id: "vi.congvan", name: "Công văn", group: ADMIN, keywords: "cong van gui de nghi tra loi" },
    TemplateInfo { id: "vi.quyetdinh", name: "Quyết định", group: ADMIN, keywords: "quyet dinh bo nhiem ban hanh" },
    TemplateInfo { id: "vi.totrinh", name: "Tờ trình", group: ADMIN, keywords: "to trinh de xuat xin phe duyet" },
    TemplateInfo { id: "vi.thongbao", name: "Thông báo", group: ADMIN, keywords: "thong bao lich nghi" },
    TemplateInfo { id: "vi.bienban", name: "Biên bản họp", group: ADMIN, keywords: "bien ban cuoc hop hoi nghi" },
    TemplateInfo { id: "vi.giaymoi", name: "Giấy mời", group: ADMIN, keywords: "giay moi hop du" },
    TemplateInfo { id: "vi.kehoach", name: "Kế hoạch", group: ADMIN, keywords: "ke hoach trien khai" },
    TemplateInfo { id: "vi.baocao", name: "Báo cáo", group: ADMIN, keywords: "bao cao ket qua tong ket" },
    TemplateInfo { id: "vi.giaygioithieu", name: "Giấy giới thiệu", group: ADMIN, keywords: "giay gioi thieu cong tac" },
    TemplateInfo { id: "vi.chuongtrinh", name: "Chương trình", group: ADMIN, keywords: "chuong trinh hoi nghi su kien lich trinh" },
    TemplateInfo { id: "vi.bangiao", name: "Biên bản bàn giao", group: ADMIN, keywords: "bien ban ban giao cong viec tai san ho so" },
    TemplateInfo { id: "vi.donnghiphep", name: "Đơn xin nghỉ phép", group: FORMS, keywords: "don xin nghi phep" },
    TemplateInfo { id: "vi.denghitamung", name: "Giấy đề nghị tạm ứng", group: FORMS, keywords: "de nghi tam ung tien ke toan" },
    TemplateInfo {
        id: "vi.denghithanhtoan", name: "Giấy đề nghị thanh toán", group: FORMS, keywords: "de nghi thanh toan tien ke toan chung tu"
    },
    TemplateInfo { id: "vi.donxinviec", name: "Đơn xin việc", group: FORMS, keywords: "don xin viec ung tuyen tuyen dung" },
    TemplateInfo { id: "vi.donthoiviec", name: "Đơn xin thôi việc", group: FORMS, keywords: "don xin thoi viec nghi viec" },
    TemplateInfo { id: "vi.donxacnhan", name: "Đơn xin xác nhận", group: FORMS, keywords: "don xin xac nhan cu tru cong tac thu nhap" },
    TemplateInfo { id: "vi.motacongviec", name: "Bản mô tả công việc", group: WORK, keywords: "mo ta cong viec jd tuyen dung vi tri" },
    TemplateInfo { id: "vi.moiphongvan", name: "Thư mời phỏng vấn", group: WORK, keywords: "thu moi phong van tuyen dung ung vien" },
    TemplateInfo { id: "vi.danhgia", name: "Phiếu đánh giá nhân viên", group: WORK, keywords: "phieu danh gia nhan vien kpi ket qua" },
    TemplateInfo { id: "vi.chaohang", name: "Thư chào hàng", group: WORK, keywords: "thu chao hang gioi thieu san pham khach hang" },
];

/// The template `name` (a [`CATALOG`] id), or `None` for a name that isn't one.
pub fn template(name: &str) -> Option<Document> {
    let info = CATALOG.iter().find(|t| t.id == name)?;
    let mut d = page();
    d.core.title = info.name.into();
    let w = d.last_section.text_width();
    let body = match name {
        "vi.congvan" => cong_van(w),
        "vi.quyetdinh" => quyet_dinh(w),
        "vi.totrinh" => to_trinh(w),
        "vi.thongbao" => thong_bao(w),
        "vi.bienban" => bien_ban(w),
        "vi.giaymoi" => giay_moi(w),
        "vi.kehoach" => ke_hoach(w),
        "vi.baocao" => bao_cao(w),
        "vi.giaygioithieu" => giay_gioi_thieu(w),
        "vi.donnghiphep" => don_nghi_phep(w),
        "vi.denghitamung" => de_nghi_tam_ung(w),
        "vi.chuongtrinh" => work::chuong_trinh(w),
        "vi.bangiao" => work::ban_giao(w),
        "vi.denghithanhtoan" => work::de_nghi_thanh_toan(w),
        "vi.donxinviec" => work::don_xin_viec(w),
        "vi.donthoiviec" => work::don_thoi_viec(w),
        "vi.donxacnhan" => work::don_xac_nhan(w),
        "vi.motacongviec" => work::mo_ta_cong_viec(w),
        "vi.moiphongvan" => work::moi_phong_van(w),
        "vi.danhgia" => work::danh_gia_nhan_vien(w),
        "vi.chaohang" => work::chao_hang(w),
        _ => return None,
    };
    d.body = body.into_iter().map(std::sync::Arc::new).collect();
    Some(d)
}

/// A blank A4 page with the decree's margins and Times New Roman 13, in Vietnamese.
fn page() -> Document {
    crate::session::blank_document(&wordcraft_geom::Region::from_tag("vi-VN"))
}

mod work;

// ---- Paragraphs

fn props(size: f32, bold: bool, italic: bool) -> CharProps {
    CharProps { size: Some(size), bold: bold.then_some(true), italic: italic.then_some(true), ..Default::default() }
}

/// A paragraph of `text` in `chr`, aligned `align`, with no space around it.
fn line(text: &str, align: Align, chr: CharProps) -> Paragraph {
    let mut p = Paragraph::with_text(text, chr);
    p.props.align = Some(align);
    p.props.space_before = Some(0.0);
    p.props.space_after = Some(0.0);
    p.props.line_spacing = Some(LineSpacing::Multiple(1.0));
    p
}

fn center(text: &str, size: f32, bold: bool) -> Paragraph {
    line(text, Align::Center, props(size, bold, false))
}

/// A body paragraph of `text` in `chr`: justified, 1.27 cm first-line indent, 6 pt after.
fn body_in(text: &str, chr: CharProps) -> Paragraph {
    let mut p = line(text, Align::Justify, chr);
    p.props.indent_first = Some(1.27 * wordcraft_geom::PT_PER_CM);
    p.props.space_after = Some(6.0);
    p.props.line_spacing = Some(LineSpacing::Multiple(1.15));
    p
}

fn body(text: &str) -> Block {
    Block::Para(body_in(text, CharProps::default()))
}

/// A body paragraph that starts with `lead` in bold.
fn body_lead(lead: &str, rest: &str) -> Block {
    let mut p = body_in(lead, props(13.0, true, false));
    let at = p.len();
    let _ = p.insert_text(at, rest, &CharProps::default());
    Block::Para(p)
}

fn blank() -> Block {
    Block::Para(line("", Align::Left, CharProps::default()))
}

// ---- Tables without borders

/// A borderless table of one row: each cell gets its paragraphs, widths are fractions of `w`.
fn columns(w: f32, cells: Vec<(f32, Vec<Paragraph>)>) -> Block {
    let mut t = Table::new(1, cells.len(), w);
    t.props.style = None;
    t.props.borders = None;
    for (i, (frac, paras)) in cells.into_iter().enumerate() {
        if let Some(g) = t.grid.get_mut(i) {
            *g = w * frac;
        }
        if let Some(cell) = t.rows.first_mut().and_then(|r| r.cells.get_mut(i)) {
            cell.props.width = Some(w * frac);
            cell.blocks = paras.into_iter().map(para_block).collect();
        }
    }
    Block::Table(t)
}

/// Room above a closing block (signatures), on the first paragraph of each of its cells.
fn lift(mut cell: Vec<Paragraph>) -> Vec<Paragraph> {
    if let Some(p) = cell.first_mut() {
        p.props.space_before = Some(12.0);
    }
    cell
}

/// The national motto, centred.
fn motto() -> Vec<Paragraph> {
    vec![center("CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM", 12.0, true), center("Độc lập - Tự do - Hạnh phúc", 13.0, true)]
}

/// The head of an administrative document: the issuing body and number on the left, the motto
/// and the place and date on the right.
fn head(w: f32, code: &str) -> Block {
    let mut left = vec![center("[TÊN CƠ QUAN CHỦ QUẢN]", 12.0, false), center("[TÊN CƠ QUAN, TỔ CHỨC]", 12.0, true), center("", 12.0, false)];
    left.push(center(&format!("Số: …/{code}"), 13.0, false));
    let mut right = motto();
    right.push(center("", 12.0, false));
    right.push(line("[Địa danh], ngày … tháng … năm 20…", Align::Center, props(13.0, false, true)));
    columns(w, vec![(0.4, left), (0.6, right)])
}

/// The kind of document in capitals and its summary under it.
fn title(kind: &str, summary: &str) -> Vec<Block> {
    let mut k = center(kind, 14.0, true);
    k.props.space_before = Some(18.0);
    let mut s = center(summary, 14.0, true);
    s.props.space_after = Some(12.0);
    vec![Block::Para(k), Block::Para(s)]
}

/// "Kính gửi: …", centred.
fn to(whom: &str) -> Block {
    let mut p = line(&format!("Kính gửi: {whom}"), Align::Center, CharProps::default());
    p.props.space_after = Some(12.0);
    Block::Para(p)
}

/// The recipients on the left and the signature block on the right.
fn sign(w: f32, recipients: &[&str], role: &str) -> Block {
    let mut left = vec![line("Nơi nhận:", Align::Left, props(12.0, true, true))];
    for r in recipients {
        left.push(line(&format!("- {r};"), Align::Left, props(11.0, false, false)));
    }
    left.push(line("- Lưu: VT, ….", Align::Left, props(11.0, false, false)));
    let mut right = vec![center(role, 13.0, true), line("(Chữ ký, dấu)", Align::Center, props(13.0, false, true))];
    for _ in 0..4 {
        right.push(center("", 13.0, false));
    }
    right.push(center("[Họ và tên]", 13.0, true));
    columns(w, vec![(0.5, lift(left)), (0.5, lift(right))])
}

/// The person signing an application: date on the right, then "Người làm đơn" and the name.
fn applicant(w: f32, who: &str) -> Block {
    let mut right = vec![line("[Địa danh], ngày … tháng … năm 20…", Align::Center, props(13.0, false, true)), center(who, 13.0, true)];
    right.push(line("(Ký và ghi rõ họ tên)", Align::Center, props(13.0, false, true)));
    for _ in 0..4 {
        right.push(center("", 13.0, false));
    }
    columns(w, vec![(0.45, vec![center("", 13.0, false)]), (0.55, lift(right))])
}

// ---- The templates

fn cong_van(w: f32) -> Vec<Block> {
    let mut b = vec![head(w, "…-…")];
    let mut s = line("V/v [trích yếu nội dung công văn]", Align::Left, props(12.0, false, false));
    s.props.space_before = Some(6.0);
    s.props.space_after = Some(12.0);
    b.push(columns(w, vec![(0.4, vec![s]), (0.6, vec![center("", 12.0, false)])]));
    b.push(to("[Tên cơ quan, tổ chức nhận]"));
    b.push(body("Thực hiện [căn cứ: văn bản, chỉ đạo hoặc kế hoạch liên quan], [tên cơ quan, tổ chức] trân trọng đề nghị [tên cơ quan nhận] [nội dung đề nghị hoặc thông tin cần trao đổi]."));
    b.push(body("[Trình bày cụ thể nội dung: lý do, số liệu, thời hạn, đầu mối phối hợp. Mỗi ý một đoạn ngắn.]"));
    b.push(body("Thông tin chi tiết xin liên hệ [họ tên, chức vụ, số điện thoại, thư điện tử]."));
    b.push(body("Trân trọng./."));
    b.push(sign(w, &["Như trên", "[Đơn vị phối hợp]"], "[QUYỀN HẠN, CHỨC VỤ CỦA NGƯỜI KÝ]"));
    b
}

fn quyet_dinh(w: f32) -> Vec<Block> {
    let mut b = vec![head(w, "QĐ-…")];
    b.extend(title("QUYẾT ĐỊNH", "Về việc [trích yếu nội dung quyết định]"));
    b.push(Block::Para(center("[THẨM QUYỀN BAN HÀNH: CHỨC VỤ NGƯỜI ĐỨNG ĐẦU]", 14.0, true)));
    b.push(blank());
    for c in [
        "Căn cứ [văn bản quy định chức năng, nhiệm vụ, quyền hạn của cơ quan, tổ chức];",
        "Căn cứ [văn bản quy định trực tiếp vấn đề cần giải quyết];",
        "Theo đề nghị của [người đứng đầu đơn vị trình].",
    ] {
        b.push(Block::Para(body_in(c, props(13.0, false, true))));
    }
    let mut qd = center("QUYẾT ĐỊNH:", 14.0, true);
    qd.props.space_before = Some(6.0);
    qd.props.space_after = Some(6.0);
    b.push(Block::Para(qd));
    b.push(body_lead("Điều 1. ", "[Nội dung quyết định: phê duyệt, bổ nhiệm, ban hành kèm theo…]."));
    b.push(body_lead("Điều 2. ", "Quyết định này có hiệu lực kể từ ngày ký."));
    b.push(body_lead("Điều 3. ", "[Chức danh người đứng đầu các đơn vị và cá nhân có liên quan] chịu trách nhiệm thi hành Quyết định này./."));
    b.push(sign(w, &["Như Điều 3", "[Cơ quan cấp trên để báo cáo]"], "[CHỨC VỤ CỦA NGƯỜI KÝ]"));
    b
}

fn to_trinh(w: f32) -> Vec<Block> {
    let mut b = vec![head(w, "TTr-…")];
    b.extend(title("TỜ TRÌNH", "Về việc [đề nghị phê duyệt …]"));
    b.push(to("[Cấp có thẩm quyền xem xét, quyết định]"));
    b.push(body_lead("1. Sự cần thiết: ", "[Nêu căn cứ và lý do phải giải quyết việc này, tình hình thực tế.]"));
    b.push(body_lead("2. Nội dung đề xuất: ", "[Phương án, phạm vi, đối tượng, thời gian thực hiện.]"));
    b.push(body_lead("3. Kinh phí và nguồn lực: ", "[Dự toán, nguồn kinh phí, nhân sự.]"));
    b.push(body_lead("4. Kiến nghị: ", "[Tên cơ quan, tổ chức] kính trình [cấp có thẩm quyền] xem xét, phê duyệt."));
    b.push(body("(Gửi kèm: [dự thảo văn bản, tài liệu liên quan])./."));
    b.push(sign(w, &["Như trên"], "[CHỨC VỤ CỦA NGƯỜI KÝ]"));
    b
}

fn thong_bao(w: f32) -> Vec<Block> {
    let mut b = vec![head(w, "TB-…")];
    b.extend(title("THÔNG BÁO", "Về việc [trích yếu nội dung thông báo]"));
    b.push(body("[Tên cơ quan, tổ chức] thông báo đến [đối tượng nhận thông báo] nội dung sau:"));
    b.push(body_lead("1. ", "[Nội dung thứ nhất: việc gì, thời gian, địa điểm.]"));
    b.push(body_lead("2. ", "[Nội dung thứ hai: yêu cầu, trách nhiệm của các bên.]"));
    b.push(body("Đề nghị [các đơn vị, cá nhân] nghiêm túc thực hiện./."));
    b.push(sign(w, &["[Các đơn vị, cá nhân liên quan]"], "[QUYỀN HẠN, CHỨC VỤ CỦA NGƯỜI KÝ]"));
    b
}

fn bien_ban(w: f32) -> Vec<Block> {
    let mut b = vec![head(w, "BB-…")];
    b.extend(title("BIÊN BẢN", "[Họp/Hội nghị về việc …]"));
    b.push(body_lead("Thời gian bắt đầu: ", "… giờ … phút, ngày … tháng … năm 20…"));
    b.push(body_lead("Địa điểm: ", "[Phòng họp, địa chỉ]"));
    b.push(body_lead("Thành phần tham dự: ", "[Họ tên, chức vụ những người dự; số vắng mặt và lý do]"));
    b.push(body_lead("Chủ trì: ", "[Họ tên, chức vụ]      Thư ký: [Họ tên, chức vụ]"));
    b.push(body_lead("Nội dung: ", ""));
    b.push(body("1. [Ý kiến, báo cáo được trình bày tại cuộc họp.]"));
    b.push(body("2. [Thảo luận: ý kiến của từng người phát biểu.]"));
    b.push(body_lead("Kết luận: ", "[Các nội dung đã thống nhất, phân công, thời hạn.]"));
    b.push(body("Cuộc họp kết thúc vào … giờ … phút cùng ngày. Biên bản đã được đọc lại cho những người dự cùng nghe và thông qua./."));
    let roles = |role: &str| {
        let mut v = vec![center(role, 13.0, true), line("(Ký, ghi rõ họ tên)", Align::Center, props(13.0, false, true))];
        for _ in 0..4 {
            v.push(center("", 13.0, false));
        }
        v.push(center("[Họ và tên]", 13.0, true));
        lift(v)
    };
    b.push(columns(w, vec![(0.5, roles("THƯ KÝ")), (0.5, roles("CHỦ TỌA"))]));
    b
}

fn giay_moi(w: f32) -> Vec<Block> {
    let mut b = vec![head(w, "GM-…")];
    b.extend(title("GIẤY MỜI", "[Dự cuộc họp/hội nghị về …]"));
    b.push(body("[Tên cơ quan, tổ chức] trân trọng kính mời:"));
    let mut who = center("[Ông/Bà Họ và tên, chức vụ, đơn vị]", 13.0, true);
    who.props.space_after = Some(6.0);
    b.push(Block::Para(who));
    b.push(body_lead("Tới dự: ", "[Tên cuộc họp, nội dung chính]."));
    b.push(body_lead("Thời gian: ", "… giờ … phút, ngày … tháng … năm 20…"));
    b.push(body_lead("Địa điểm: ", "[Phòng họp, địa chỉ]."));
    b.push(body("Đề nghị [Ông/Bà] mang theo [tài liệu cần chuẩn bị]. Thông tin liên hệ: [họ tên, số điện thoại]."));
    b.push(body("Rất mong [Ông/Bà] đến dự đúng giờ./."));
    b.push(sign(w, &["Như trên"], "[QUYỀN HẠN, CHỨC VỤ CỦA NGƯỜI KÝ]"));
    b
}

fn ke_hoach(w: f32) -> Vec<Block> {
    let mut b = vec![head(w, "KH-…")];
    b.extend(title("KẾ HOẠCH", "[Triển khai thực hiện …]"));
    for (h, t) in [
        ("I. MỤC ĐÍCH, YÊU CẦU", "[Kết quả cần đạt; yêu cầu về chất lượng, tiến độ.]"),
        ("II. NỘI DUNG, NHIỆM VỤ", "[Liệt kê từng nhiệm vụ, đơn vị chủ trì, đơn vị phối hợp, thời hạn hoàn thành.]"),
        ("III. KINH PHÍ", "[Nguồn kinh phí và dự toán.]"),
        ("IV. TỔ CHỨC THỰC HIỆN", "[Phân công trách nhiệm; chế độ báo cáo; đầu mối theo dõi.]"),
    ] {
        let mut p = line(h, Align::Left, props(13.0, true, false));
        p.props.space_before = Some(6.0);
        p.props.space_after = Some(6.0);
        b.push(Block::Para(p));
        b.push(body(t));
    }
    b.push(body("Trên đây là Kế hoạch [tên kế hoạch]; yêu cầu các đơn vị, cá nhân liên quan triển khai thực hiện./."));
    b.push(sign(w, &["[Cấp trên để báo cáo]", "[Các đơn vị thực hiện]"], "[QUYỀN HẠN, CHỨC VỤ CỦA NGƯỜI KÝ]"));
    b
}

fn bao_cao(w: f32) -> Vec<Block> {
    let mut b = vec![head(w, "BC-…")];
    b.extend(title("BÁO CÁO", "[Kết quả thực hiện … năm 20…]"));
    for (h, t) in [
        ("I. TÌNH HÌNH THỰC HIỆN", "[Những việc đã làm, số liệu so với kế hoạch và cùng kỳ.]"),
        ("II. KHÓ KHĂN, VƯỚNG MẮC", "[Những hạn chế và nguyên nhân.]"),
        ("III. PHƯƠNG HƯỚNG, KIẾN NGHỊ", "[Nhiệm vụ kỳ tới; đề xuất với cấp trên.]"),
    ] {
        let mut p = line(h, Align::Left, props(13.0, true, false));
        p.props.space_before = Some(6.0);
        p.props.space_after = Some(6.0);
        b.push(Block::Para(p));
        b.push(body(t));
    }
    b.push(body("Trên đây là báo cáo [tên báo cáo] của [tên cơ quan, tổ chức]./."));
    b.push(sign(w, &["[Cơ quan nhận báo cáo]"], "[QUYỀN HẠN, CHỨC VỤ CỦA NGƯỜI KÝ]"));
    b
}

fn giay_gioi_thieu(w: f32) -> Vec<Block> {
    let mut b = vec![head(w, "GGT-…")];
    b.extend(title("GIẤY GIỚI THIỆU", ""));
    b.push(to("[Tên cơ quan, tổ chức được giới thiệu đến]"));
    b.push(body("[Tên cơ quan, tổ chức] trân trọng giới thiệu:"));
    b.push(body_lead("Ông/Bà: ", "[Họ và tên]"));
    b.push(body_lead("Chức vụ: ", "[Chức vụ, đơn vị công tác]"));
    b.push(body_lead("Được cử đến: ", "[Tên cơ quan, tổ chức]"));
    b.push(body_lead("Về việc: ", "[Nội dung công việc]"));
    b.push(body("Đề nghị Quý cơ quan tạo điều kiện để Ông/Bà [Họ và tên] hoàn thành nhiệm vụ."));
    b.push(body_lead("Giấy này có giá trị đến hết ngày: ", "…/…/20…"));
    b.push(sign(w, &["Như trên"], "[QUYỀN HẠN, CHỨC VỤ CỦA NGƯỜI KÝ]"));
    b
}

fn don_nghi_phep(w: f32) -> Vec<Block> {
    let mut b: Vec<Block> = motto().into_iter().map(Block::Para).collect();
    b.extend(title("ĐƠN XIN NGHỈ PHÉP", ""));
    b.push(to("[Ban Giám đốc; Trưởng phòng …; Phòng Hành chính - Nhân sự]"));
    b.push(body_lead("Tôi tên là: ", "…………………………………… Mã nhân viên: ……………"));
    b.push(body_lead("Chức vụ, bộ phận: ", "……………………………………………………………"));
    b.push(body_lead("Nay tôi làm đơn này xin nghỉ phép: ", "… ngày, từ ngày …/…/20… đến hết ngày …/…/20…"));
    b.push(body_lead("Lý do: ", "……………………………………………………………………………"));
    b.push(body_lead("Công việc được bàn giao cho: ", "…………………………… (bộ phận: ……………)"));
    b.push(body_lead("Trong thời gian nghỉ, liên hệ tôi qua số điện thoại: ", "……………………"));
    b.push(body("Tôi xin cam kết hoàn tất bàn giao công việc trước khi nghỉ. Kính mong được xem xét, chấp thuận."));
    b.push(applicant(w, "Người làm đơn"));
    b
}

fn de_nghi_tam_ung(w: f32) -> Vec<Block> {
    let left =
        vec![line("Đơn vị: [Tên công ty]", Align::Left, props(12.0, true, false)), line("Bộ phận: ……………", Align::Left, props(12.0, false, false))];
    let right = vec![line("Số: ……………", Align::Right, props(12.0, false, false))];
    let mut b = vec![columns(w, vec![(0.6, left), (0.4, right)])];
    b.extend(title("GIẤY ĐỀ NGHỊ TẠM ỨNG", "Ngày … tháng … năm 20…"));
    b.push(to("[Giám đốc; Kế toán trưởng]"));
    b.push(body_lead("Tên tôi là: ", "……………………………………………………………"));
    b.push(body_lead("Bộ phận (hoặc địa chỉ): ", "……………………………………………………"));
    b.push(body_lead("Đề nghị cho tạm ứng số tiền: ", "…………………… đồng"));
    b.push(body_lead("Viết bằng chữ: ", "…………………………………………………………"));
    b.push(body_lead("Lý do tạm ứng: ", "……………………………………………………………"));
    b.push(body_lead("Thời hạn thanh toán: ", "…/…/20…"));
    let who = |role: &str| {
        let mut v = vec![center(role, 12.0, true), line("(Ký, họ tên)", Align::Center, props(12.0, false, true))];
        for _ in 0..4 {
            v.push(center("", 12.0, false));
        }
        lift(v)
    };
    b.push(columns(w, vec![(0.25, who("Giám đốc")), (0.25, who("Kế toán trưởng")), (0.25, who("Phụ trách bộ phận")), (0.25, who("Người đề nghị"))]));
    b
}

#[cfg(test)]
mod tests;
