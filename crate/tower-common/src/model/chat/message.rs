use serde::{Deserialize, Serialize};

use crate::{bincode_decode, bincode_encode, user::UserInfoResp};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename = "um")]
pub struct UserMessage {
    #[serde(rename = "ui")]
    pub user_id: String,
    #[serde(rename = "m")]
    pub message: Message,
    #[serde(rename = "st")]
    pub send_time: f64,
}

impl UserMessage {
    pub fn joined(user: UserInfoResp, send_time: f64) -> Self {
        Self {
            user_id: user.user_id.clone(),
            message: Message::Joined(user),
            send_time: send_time,
        }
    }

    pub fn text(user: UserInfoResp, send_time: f64, text: String) -> Self {
        Self {
            user_id: user.user_id.clone(),
            message: Message::Text(text),
            send_time: send_time,
        }
    }

    pub fn image(user: UserInfoResp, send_time: f64, image: String) -> Self {
        Self {
            user_id: user.user_id.clone(),
            message: Message::Image(image),
            send_time: send_time,
        }
    }
    pub fn inputing(user: UserInfoResp, send_time: f64) -> Self {
        Self {
            user_id: user.user_id.clone(),
            message: Message::Inputing,
            send_time: send_time,
        }
    }
    pub fn inputed(user: UserInfoResp, send_time: f64) -> Self {
        Self {
            user_id: user.user_id.clone(),
            message: Message::Inputed,
            send_time: send_time,
        }
    }
    pub fn leave(user: UserInfoResp, send_time: f64) -> Self {
        Self {
            user_id: user.user_id.clone(),
            message: Message::Leave,
            send_time: send_time,
        }
    }
}

impl UserMessage {
    pub fn to_packet(&self) -> Box<[u8]> {
        bincode_encode(self).as_bytes().to_vec().into_boxed_slice()
    }

    pub fn from_packet(packet: Box<[u8]>) -> Self {
        let message = String::from_utf8_lossy(&packet);
        bincode_decode(&message)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum Message {
    ///connect
    Joined(UserInfoResp),
    ///文本消息
    Text(String),
    ///图片消息
    Image(String),
    ///输入中
    Inputing,
    ///输入结束
    Inputed,
    ///disconnect
    Leave,
    CopyRoom,
}
