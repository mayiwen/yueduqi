//// 主页展示个人网站logo src\mayiwen.rs
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Url {
    url: String
}
use crate::{app::invoke, myw};
#[component]
pub fn Logo() -> Element {
    let mut platform: Signal<String> = use_signal(|| "".to_string());
    let mut version: Signal<String> = use_signal(|| "".to_string());
    let open = move |e: String| {
        spawn(async move {
            let url = Url{url: e};
            let args = serde_wasm_bindgen::to_value(&url).unwrap();
            invoke("open_my_url", args).await;
        });
    };
    rsx! {
        div {
            style: "width: 100%; text-align: center; margin-top: 100px",
              onmounted: move |data: Event<MountedData>| {
                  spawn(async move {
                        let a = "".to_string();
                        let args = serde_wasm_bindgen::to_value(&a).unwrap();
                        let new_msg: String = crate::app::invoke("platform", args)
                            .await
                            .as_string()
                            .unwrap_or_else(|| "".to_string());
                        platform.set(new_msg);
                          let a = "".to_string();
                        let args = serde_wasm_bindgen::to_value(&a).unwrap();
                        let v: String = crate::app::invoke("version", args)
                        .await
                        .as_string()
                        .unwrap_or_else(|| "".to_string());
                        version.set(v);
                    });
             },
            a {
                target: "_blank", // Opens in new tab
                img {
                    src: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAMgAAABLAgMAAABIEiB7AAAADFBMVEX8AABHcEz6AAD6AADtPLgpAAAABHRSTlP+AGG+hRXDYwAABAxJREFUSMfNlzFv20YUx59IqACR0JvST3DpBwgY1EXRCugUFAUEWEeexStMSJNTIabdvSXgyQGSDsVl8tTAQzVlLRDEjA0vAYJOmjupQwsU7aChQZr0HcWj7o6xKS1FbxAk8f3u3nv3f++OQNce8B8j8WxtpBesjXTbayMZWRuBTpOtsJAIRAMRBxbCXPUtnBSjNgPzLKTXqh5BMWp+9n0LSf0mJHQsJKtyzN7K8ee0FkxuIbmV47SOZFMDCaGzayL1BJZ/KaQP4rPq2SdSDHXkS9MxzPFyV906kkM5gsqu54RLxFkJSf0+0AMtmxltQrpt7qoshq06MqEuKiL7bXJSITlJWrSUWYEc2sGfKW+h0nHXi8ofof8u5FAtDZWOs7ZS5rsRaX6uIRg7EO5oyJmNSKfONIRhjjtJqczIK5Gv35bjr4WCFsIEJX3c/q6nIfJpqjIr85F0aNTSkMTHQPJABVbaGQgntO9pSOrzVqhKpL+w802EBZS1dcRj7b6q/qjw/7VP707K8aOcyKM8MJBQcNfIUORbRdmiCdFjwWiTlol4VpYd2p3qGUOnMu9qJBO5Xi9MKjS4GklvOEaJwUZfJawMuob0PvQNJIVjlbBFabh9G2HgmYUM4NCrkRCI1WFAmZwW2/KmEaEJWOcLa9cc821kowFJry2iBa0fmP2RB7Zfs8wzw78Om4ZJYndch45hZiT519zRDAYD6yCMccYQXFEh+AOj0TxLLD8HubROwa2a0hjniHXPOJgHYVY8xK0gJRLm0kD3jFkJTF2xmFqUyBgN7opEmzh6ZfZkXt49TstYcBESwpTB5Uf/wDr3x6gvDiKElS4YEvlK9vPM0Y/YBuQpyhbT5clDZjWEF4fGE4wmsBrGpUi6WMQV3GPupTEbSBdQOU/Qr2XrV2N4CTKGv3ERmS9iO3bvistVjtWDG5k4qyZZZmAWolwyf2UkRc2NwVNbufPsWfgmnMXiHp3Pf9qbx3tSLfhx+uj3X6bl7m9IzXSUYHq3bvHX0wsuhvTCu3j4nH0nq/Hnl9HHN91PlZIFLiILZiHF3vHxKOocbWHG7m/eDoaMHKEOgwMuXtwOlud+jr4p8W/tcBqTB0OJ/HPzo8dM3EFpd7a36H2yRGSJxqqTIRLnZH8fkc//+ADcAulP6Yg+JGS5SjZHv2YVMpqQ4ReIfPvD+4QyWiADC9l  G39RGIrIfka0jRNLvb5BBgUSdkXRMQ5ZdukAOGOFzRJLj6eYIke0i/EfvmUhatRREknPCiES4OHzJ6R1U27lMsoFEVefHHjaIX51EBJW8E4ud2YDu7i62kp6cLG9KqOVN61o8bbjzR2Bf4DPRgPTAluQ3TW8WKaz6krS8KG6s/S62N1sb+d+9V/4Lb2fNIm6fVJUAAAAASUVORK5CYII="
                }
            }
            p {     "欢迎使用一文小说阅读器"
            }
            p {
                "https://mayiwen.com/yueduqi"
            }
            p {
                "当前系统：{platform}, 当前版本：{version}"
            }
            p {
                myw::Button{
                    onclick: move |_| open("https://mayiwen.com/yueduqi/yinsishengming".to_string()),
                    "隐私声明"},
                span {
                    style: "display: inline-block; transform: translateY(6px); margin-left: 25px;",
                    "豫ICP备2022018473号-2A"}
            }
        }
    }
}
