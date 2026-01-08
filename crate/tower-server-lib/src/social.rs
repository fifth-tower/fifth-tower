use tower_common::{social::InitReportReq, TowerResource, Urlable};

pub fn init_social_report(host: String, target_id: String, target_type: i16) {
    tokio::spawn(async move {
        tower_reqwest::post(
            &TowerResource::Report.url(&host, "/init"),
            InitReportReq {
                target_id,
                target_type,
            },
            None,
        )
        .await
        .unwrap();
    });
}
