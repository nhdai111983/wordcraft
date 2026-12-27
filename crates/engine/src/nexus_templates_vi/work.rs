//! Templates for hiring, staff and customers: applications, handover, appraisal, letters. The
//! wording is our own; none of them is a contract.

use wordcraft_doc::props::Align;
use wordcraft_doc::{Block, Table, para_block};

use super::{applicant, blank, body, body_lead, center, columns, head, lift, line, motto, props, sign, title, to};

/// A bordered table with `names` as its header row and `rows` under it; `widths` are fractions of `w`.
fn grid(w: f32, widths: &[f32], names: &[&str], rows: &[&[&str]]) -> Block {
    let mut t = Table::new(rows.len() + 1, names.len(), w);
    for (i, f) in widths.iter().enumerate() {
        if let Some(g) = t.grid.get_mut(i) {
            *g = w * f;
        }
    }
    for (r, row) in t.rows.iter_mut().enumerate() {
        row.props.header = r == 0;
        let texts = if r == 0 { names } else { rows.get(r - 1).copied().unwrap_or_default() };
        for (i, cell) in row.cells.iter_mut().enumerate() {
            cell.props.width = widths.get(i).map(|f| w * f);
            let text = texts.get(i).copied().unwrap_or("");
            let mut p = if r == 0 { center(text, 12.0, true) } else { line(text, Align::Left, props(12.0, false, false)) };
            p.props.space_before = Some(3.0);
            p.props.space_after = Some(3.0);
            cell.blocks = vec![para_block(p)];
        }
    }
    Block::Table(t)
}

/// A section heading in bold.
fn heading(text: &str) -> Block {
    let mut p = line(text, Align::Left, props(13.0, true, false));
    p.props.space_before = Some(9.0);
    p.props.space_after = Some(6.0);
    p.props.keep_next = Some(true);
    Block::Para(p)
}

/// Signature columns of equal width: each role in capitals, "(Ký, ghi rõ họ tên)" and room to sign.
fn signatures(w: f32, roles: &[&str]) -> Block {
    let each = 1.0 / roles.len().max(1) as f32;
    let cell = |role: &&str| {
        let mut v = vec![center(role, 13.0, true), line("(Ký, ghi rõ họ tên)", Align::Center, props(12.0, false, true))];
        v.extend((0..4).map(|_| center("", 13.0, false)));
        (each, lift(v))
    };
    columns(w, roles.iter().map(cell).collect())
}

/// A company's letterhead: its name, address and contacts. The date stands above the signature.
fn letterhead() -> Vec<Block> {
    let small = |t: &str| Block::Para(line(t, Align::Left, props(11.0, false, false)));
    vec![
        Block::Para(line("[TÊN CÔNG TY]", Align::Left, props(13.0, true, false))),
        small("Địa chỉ: [Số nhà, đường, phường/xã, tỉnh/thành phố]"),
        small("Điện thoại: [Số điện thoại] · Email: [Địa chỉ email]"),
    ]
}

/// "[Địa danh], ngày …" at the right, above signature columns.
fn dated() -> Block {
    let mut p = line("[Địa danh], ngày … tháng … năm 20…", Align::Right, props(13.0, false, true));
    p.props.space_before = Some(12.0);
    Block::Para(p)
}

fn formal(kind: &str) -> Vec<Block> {
    let mut b: Vec<Block> = motto().into_iter().map(Block::Para).collect();
    b.extend(title(kind, ""));
    b
}

pub(super) fn don_xin_viec(w: f32) -> Vec<Block> {
    let mut b = formal("ĐƠN XIN VIỆC");
    b.push(to("[Ban Giám đốc, Phòng Nhân sự công ty …]"));
    b.push(body_lead("Tôi tên là: ", "[Họ và tên]      Ngày sinh: …/…/……"));
    b.push(body_lead("Địa chỉ liên hệ: ", "[Địa chỉ hiện nay]"));
    b.push(body_lead("Điện thoại: ", "[Số điện thoại]      Email: [Địa chỉ email]"));
    b.push(body_lead("Trình độ chuyên môn: ", "[Bằng cấp, ngành học, trường, năm tốt nghiệp]"));
    b.push(body("Qua [nguồn tin tuyển dụng], tôi được biết Quý công ty đang tuyển vị trí [tên vị trí]. Tôi nhận thấy kinh nghiệm và kỹ năng của mình phù hợp với công việc này nên làm đơn xin được ứng tuyển."));
    b.push(body_lead("Kinh nghiệm: ", "[Nơi đã làm, công việc chính, kết quả nổi bật kèm số liệu.]"));
    b.push(body_lead("Kỹ năng: ", "[Kỹ năng chuyên môn, tin học, ngoại ngữ.]"));
    b.push(body("Tôi có thể bắt đầu làm việc từ ngày …/…/20… và mong có dịp trao đổi trực tiếp với Quý công ty. Hồ sơ gửi kèm gồm: [sơ yếu lý lịch, bản sao bằng cấp, giấy tờ khác]."));
    b.push(body("Xin chân thành cảm ơn."));
    b.push(applicant(w, "Người làm đơn"));
    b
}

pub(super) fn don_thoi_viec(w: f32) -> Vec<Block> {
    let mut b = formal("ĐƠN XIN THÔI VIỆC");
    b.push(to("[Ban Giám đốc; Trưởng phòng …; Phòng Nhân sự]"));
    b.push(body_lead("Tôi tên là: ", "[Họ và tên]      Mã nhân viên: ……………"));
    b.push(body_lead("Chức vụ, bộ phận: ", "……………………………………………………………"));
    b.push(body("Nay tôi làm đơn này xin được thôi việc kể từ ngày …/…/20…."));
    b.push(body_lead("Lý do: ", "……………………………………………………………………………"));
    b.push(body("Từ nay đến ngày nghỉ, tôi sẽ hoàn thành các việc đang làm và bàn giao đầy đủ hồ sơ, tài sản, công việc cho [người nhận bàn giao]."));
    b.push(body("Tôi cảm ơn Ban Giám đốc và các đồng nghiệp đã giúp đỡ trong thời gian qua, và mong đơn này được xem xét, chấp thuận."));
    b.push(applicant(w, "Người làm đơn"));
    b
}

pub(super) fn don_xac_nhan(w: f32) -> Vec<Block> {
    let mut b = formal("ĐƠN XIN XÁC NHẬN");
    b.push(to("[Cơ quan, tổ chức xác nhận]"));
    b.push(body_lead("Tôi tên là: ", "[Họ và tên]      Ngày sinh: …/…/……"));
    b.push(body_lead("Địa chỉ: ", "[Nơi ở hiện nay]"));
    b.push(body_lead("Điện thoại: ", "[Số điện thoại]"));
    b.push(body_lead("Đề nghị xác nhận nội dung: ", "[Việc cần xác nhận: nơi ở, thời gian công tác, thu nhập]"));
    b.push(body_lead("Để dùng vào việc: ", "[Mục đích sử dụng]"));
    b.push(body("Tôi xin cam đoan những điều khai trên là đúng sự thật. Kính mong được xem xét, xác nhận."));
    let mut confirm = vec![center("XÁC NHẬN CỦA CƠ QUAN", 13.0, true), line("(Ký, đóng dấu)", Align::Center, props(13.0, false, true))];
    confirm.extend((0..4).map(|_| center("", 13.0, false)));
    let mut who = vec![line("[Địa danh], ngày … tháng … năm 20…", Align::Center, props(13.0, false, true)), center("Người làm đơn", 13.0, true)];
    who.push(line("(Ký và ghi rõ họ tên)", Align::Center, props(13.0, false, true)));
    b.push(columns(w, vec![(0.5, lift(confirm)), (0.5, lift(who))]));
    b
}

pub(super) fn de_nghi_thanh_toan(w: f32) -> Vec<Block> {
    let left =
        vec![line("Đơn vị: [Tên công ty]", Align::Left, props(12.0, true, false)), line("Bộ phận: ……………", Align::Left, props(12.0, false, false))];
    let mut b = vec![columns(w, vec![(0.6, left), (0.4, vec![line("Số: ……………", Align::Right, props(12.0, false, false))])])];
    b.extend(title("GIẤY ĐỀ NGHỊ THANH TOÁN", "Ngày … tháng … năm 20…"));
    b.push(to("[Giám đốc; Kế toán trưởng]"));
    b.push(body_lead("Họ và tên người đề nghị: ", "………………………………… Bộ phận: ……………"));
    b.push(body_lead("Nội dung thanh toán: ", "……………………………………………………"));
    b.push(grid(
        w,
        &[0.08, 0.42, 0.2, 0.15, 0.15],
        &["STT", "Nội dung chi", "Số chứng từ", "Số tiền", "Ghi chú"],
        &[&["1"], &["2"], &["3"], &["", "Cộng"]],
    ));
    b.push(blank());
    b.push(body_lead("Số tiền bằng chữ: ", "………………………………………………………"));
    b.push(body_lead("Hình thức: ", "[Tiền mặt / Chuyển khoản]"));
    b.push(body("(Kèm theo … chứng từ gốc.)"));
    b.push(signatures(w, &["Người đề nghị", "Kế toán trưởng", "Giám đốc"]));
    b
}

pub(super) fn ban_giao(w: f32) -> Vec<Block> {
    let mut b = vec![head(w, "BB-…")];
    b.extend(title("BIÊN BẢN BÀN GIAO", "[Công việc, tài sản, hồ sơ]"));
    b.push(body("Hôm nay, ngày … tháng … năm 20…, tại [địa điểm], chúng tôi gồm có:"));
    b.push(body_lead("Bên giao: ", "[Họ và tên] — [Chức vụ, bộ phận]"));
    b.push(body_lead("Bên nhận: ", "[Họ và tên] — [Chức vụ, bộ phận]"));
    b.push(body_lead("Người chứng kiến: ", "[Họ và tên] — [Chức vụ, bộ phận]"));
    b.push(body("Hai bên thống nhất bàn giao các nội dung sau:"));
    b.push(grid(
        w,
        &[0.08, 0.42, 0.12, 0.2, 0.18],
        &["STT", "Công việc, tài sản, hồ sơ", "Số lượng", "Tình trạng", "Ghi chú"],
        &[&["1"], &["2"], &["3"], &["4"]],
    ));
    b.push(blank());
    b.push(body_lead("Việc còn dang dở: ", "[Tên việc, đã làm đến đâu, hạn hoàn thành.]"));
    b.push(body("Kể từ khi ký biên bản, bên nhận chịu trách nhiệm về các nội dung đã nhận. Biên bản lập thành … bản có nội dung như nhau, mỗi bên giữ … bản./."));
    b.push(signatures(w, &["BÊN GIAO", "BÊN NHẬN", "NGƯỜI CHỨNG KIẾN"]));
    b
}

pub(super) fn mo_ta_cong_viec(w: f32) -> Vec<Block> {
    let mut b = letterhead();
    b.extend(title("BẢN MÔ TẢ CÔNG VIỆC", "[Tên vị trí]"));
    b.push(grid(
        w,
        &[0.35, 0.65],
        &["Mục", "Nội dung"],
        &[
            &["Bộ phận", "[Phòng, ban]"],
            &["Báo cáo cho", "[Chức vụ quản lý trực tiếp]"],
            &["Nơi làm việc", "[Địa điểm, ca làm việc]"],
            &["Số người cần", "…"],
        ],
    ));
    for (h, items) in [
        ("1. Mục đích công việc", &["[Vị trí này có để làm gì, đóng góp gì cho bộ phận.]"][..]),
        ("2. Nhiệm vụ chính", &["- [Nhiệm vụ hằng ngày]", "- [Nhiệm vụ theo tuần, theo tháng]", "- [Phối hợp với bộ phận nào, về việc gì]"]),
        ("3. Yêu cầu", &["- [Bằng cấp, kinh nghiệm]", "- [Kỹ năng bắt buộc]", "- [Điểm cộng]"]),
        ("4. Quyền lợi", &["- [Lương, thưởng]", "- [Bảo hiểm, ngày nghỉ]", "- [Đào tạo, thăng tiến]"]),
        ("5. Cách đánh giá", &["[Chỉ tiêu đo được, kỳ đánh giá.]"]),
    ] {
        b.push(heading(h));
        b.extend(items.iter().map(|t| body(t)));
    }
    b.push(dated());
    b.push(signatures(w, &["NGƯỜI LẬP", "TRƯỞNG BỘ PHẬN"]));
    b
}

pub(super) fn danh_gia_nhan_vien(w: f32) -> Vec<Block> {
    let mut b = letterhead();
    b.extend(title("PHIẾU ĐÁNH GIÁ NHÂN VIÊN", "Kỳ đánh giá: [Quý …/20…]"));
    b.push(body_lead("Họ và tên: ", "[Họ và tên]      Mã nhân viên: ……………"));
    b.push(body_lead("Chức vụ, bộ phận: ", "……………………………      Người đánh giá: ……………"));
    b.push(grid(
        w,
        &[0.08, 0.44, 0.16, 0.16, 0.16],
        &["STT", "Tiêu chí", "Trọng số", "Tự chấm (1–5)", "Quản lý chấm (1–5)"],
        &[
            &["1", "Khối lượng và chất lượng công việc", "40%"],
            &["2", "Đúng hạn, đúng quy trình", "20%"],
            &["3", "Chủ động, giải quyết vấn đề", "20%"],
            &["4", "Phối hợp với đồng nghiệp, khách hàng", "10%"],
            &["5", "Kỷ luật, chuyên cần", "10%"],
        ],
    ));
    for (h, t) in [
        ("Việc làm tốt trong kỳ", "[Nêu 2–3 kết quả cụ thể.]"),
        ("Điểm cần cải thiện", "[Nêu 1–2 điểm và cách hỗ trợ.]"),
        ("Mục tiêu kỳ tới", "[Mục tiêu đo được, hạn hoàn thành.]"),
    ] {
        b.push(heading(h));
        b.push(body(t));
    }
    b.push(dated());
    b.push(signatures(w, &["NHÂN VIÊN", "NGƯỜI ĐÁNH GIÁ"]));
    b
}

pub(super) fn chuong_trinh(w: f32) -> Vec<Block> {
    let mut b = vec![head(w, "CTr-…")];
    b.extend(title("CHƯƠNG TRÌNH", "[Hội nghị, sự kiện …]"));
    b.push(body_lead("Thời gian: ", "từ … giờ … phút, ngày … tháng … năm 20…"));
    b.push(body_lead("Địa điểm: ", "[Hội trường, địa chỉ]"));
    b.push(grid(
        w,
        &[0.2, 0.5, 0.3],
        &["Thời gian", "Nội dung", "Người thực hiện"],
        &[
            &["08:00 – 08:30", "Đón tiếp đại biểu", "[Ban tổ chức]"],
            &["08:30 – 08:45", "Tuyên bố lý do, giới thiệu đại biểu", "[Người dẫn chương trình]"],
            &["08:45 – 09:30", "[Báo cáo chính]", "[Họ tên, chức vụ]"],
            &["09:30 – 10:30", "Thảo luận", "[Người điều hành]"],
            &["10:30 – 11:00", "Phát biểu kết luận, bế mạc", "[Họ tên, chức vụ]"],
        ],
    ));
    b.push(sign(w, &["[Đại biểu dự]", "[Ban tổ chức]"], "TM. BAN TỔ CHỨC"));
    b
}

pub(super) fn moi_phong_van(w: f32) -> Vec<Block> {
    let mut b = letterhead();
    b.extend(title("THƯ MỜI PHỎNG VẤN", ""));
    b.push(to("[Anh/Chị Họ và tên]"));
    b.push(body("Cảm ơn [Anh/Chị] đã quan tâm và gửi hồ sơ ứng tuyển vị trí [tên vị trí]. Hồ sơ của [Anh/Chị] phù hợp với yêu cầu của chúng tôi, và chúng tôi trân trọng mời [Anh/Chị] đến trao đổi trực tiếp:"));
    b.push(body_lead("Thời gian: ", "… giờ … phút, ngày … tháng … năm 20…"));
    b.push(body_lead("Địa điểm: ", "[Địa chỉ, tầng, phòng] hoặc [đường dẫn họp trực tuyến]"));
    b.push(body_lead("Người phỏng vấn: ", "[Họ tên, chức vụ]"));
    b.push(body_lead("Chuẩn bị: ", "[Giấy tờ, bài làm mẫu cần mang theo]"));
    b.push(body("[Anh/Chị] vui lòng xác nhận trước ngày …/…/20… qua email hoặc số điện thoại [số điện thoại]. Nếu giờ hẹn chưa tiện, hãy báo để chúng tôi sắp xếp lại."));
    b.push(body("Trân trọng,"));
    b.push(applicant(w, "Phòng Nhân sự"));
    b
}

pub(super) fn chao_hang(w: f32) -> Vec<Block> {
    let mut b = letterhead();
    b.extend(title("THƯ CHÀO HÀNG", "[Tên sản phẩm, dịch vụ]"));
    b.push(to("[Quý công ty, Quý khách hàng]"));
    b.push(body("[Tên công ty] chuyên cung cấp [sản phẩm, dịch vụ] từ năm …. Chúng tôi hiểu Quý khách đang cần [nhu cầu của khách], và xin gửi tới Quý khách đề nghị sau:"));
    b.push(grid(
        w,
        &[0.08, 0.42, 0.15, 0.175, 0.175],
        &["STT", "Sản phẩm, dịch vụ", "Đơn vị", "Đơn giá", "Ưu đãi"],
        &[&["1", "[Tên, quy cách]"], &["2", "[Tên, quy cách]"], &["3", "[Tên, quy cách]"]],
    ));
    b.push(heading("Vì sao nên chọn chúng tôi"));
    for t in ["- [Lợi ích 1, kèm số liệu hoặc khách hàng đã dùng]", "- [Lợi ích 2]", "- [Bảo hành, hỗ trợ sau bán hàng]"] {
        b.push(body(t));
    }
    b.push(body_lead("Giao hàng, thanh toán: ", "[Thời gian giao, cách thanh toán]. Giá có hiệu lực đến ngày …/…/20…."));
    b.push(body("Quý khách cần tư vấn hoặc xem hàng mẫu, xin liên hệ [họ tên, số điện thoại]. Chúng tôi rất mong được phục vụ Quý khách."));
    b.push(body("Trân trọng,"));
    b.push(applicant(w, "Đại diện công ty"));
    b
}
