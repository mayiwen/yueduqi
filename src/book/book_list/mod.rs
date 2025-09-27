use super::models::Book;
use crate::book;
use crate::mayiwen;
use crate::myw;
use dioxus::prelude::*;
pub mod add;
#[component]
pub fn I(is_book_list: ReadOnlySignal<bool>, book_click: EventHandler<Book>) -> Element {
    let display_style = if is_book_list() {
        "height: 100%; padding: 0 2px;"
    } else {
        "height: 100%; padding: 0 2px;"
    };
    rsx! {
       div {
           style: "{display_style}",

           BookList {
               book_click
           }
       }
    }
}

#[component]
pub fn BookList(book_click: EventHandler<Book>) -> Element {
    let mut book_vec: Signal<Vec<Book>> = use_signal(|| {
        let mut vec = vec![];
        // let book1 = Book {
        //     path: "C:/download/西游记.txt".to_string(),
        //     name: "西游记".to_string(),
        //     total_line: 0,
        //     line_index: 0,
        //     font_index: 0,
        // };
        // let book2 = Book {
        //     path: "C:/download/水浒传.txt".to_string(),
        //     name: "水浒传".to_string(),
        //     total_line: 0,
        //     line_index: 0,
        //     font_index: 0,
        // };
        // let book3 = Book {
        //     path: "C:/download/三国演义.txt".to_string(),
        //     name: "三国演义".to_string(),
        //     total_line: 0,
        //     line_index: 0,
        //     font_index: 0,
        // };
        // vec.push(book1);
        // vec.push(book3);
        // vec.push(book2);
        // vec
        match crate::util::storage::load_books() {
            Ok(ret) => ret,
            Err(_) => vec,
        }
    });
    let on_delete = move |index: usize| {
        book_vec.write().remove(index);
        crate::util::storage::save_books(&book_vec.write());
    };
    let mut messages = consume_context::<Signal<Vec<myw::MessageItem>>>();
    let on_move_up = move |index: usize| {
        let mut books = book_vec.write();
        if index > 0 {
            // 确保不是第一个元素

            let book = books.remove(index);
            books.insert(index - 1, book);
            crate::util::storage::save_books(&books);
        } else {
            // let mut messages = consume_context::<Signal<Vec<myw::MessageItem>>>();
            messages.write().push(myw::MessageItem {
                t: myw::MessageType::WARNING,
                m: "当前是第一个，无法上移".to_string(),
                pin: false,
            });
        }
    };
    let on_move_down = move |index: usize| {
        let mut books = book_vec.write();
        if index < books.len() - 1 {
            // 确保不是最后一个元素
            let book = books.remove(index);
            books.insert(index + 1, book);
            crate::util::storage::save_books(&books);
        } else {
            messages.write().push(myw::MessageItem {
                t: myw::MessageType::WARNING,
                m: "当前是最后一个，无法下移".to_string(),
                pin: false,
            });
        }
    };
    let add_path = move |book_path: String| {
        let mut books = book_vec.write();
        let path_exists = books.iter().any(|book| book.path == book_path);

        if path_exists {
            messages.write().push(myw::MessageItem {
                t: myw::MessageType::ERROR,
                m: "已添加过该书，无法再次添加。".to_string(),
                pin: false,
            });
        } else {
            books.push(Book {
                path: book_path.clone(),
                name: crate::util::extract_file_name(&book_path, false).to_string(),
                total_line: 0,
                line_index: 0,
                font_index: 0,
            });
            crate::util::storage::save_books(&books);
        }
    };

    rsx! {
       myw::Gap { h: "12"  }
       add::I { add_path }
       div {
           myw::Gap { h: "8"  }
           for (row_index, item) in book_vec.read().iter().enumerate() {
               BookItem{
                    key: "{row_index}",
                    book: item.clone(),
                    index: row_index,
                    remove: on_delete,
                    up: on_move_up,
                    down: on_move_down,
                    book_click: book_click,

               },
               myw::Gap{h: "8"}
           }
       }
       mayiwen::Logo {  }
    }
}

#[component]
pub fn BookItem(
    book: Book,
    index: usize,
    remove: EventHandler<usize>,
    up: EventHandler<usize>,
    down: EventHandler<usize>,
    book_click: EventHandler<Book>,
) -> Element {
    rsx! {
        div {
            style: "border: 1px solid var(--myw-border);
                borderRadius: 6px;
                height: 100px;
                position: 'relative';
                marginBottom: '10px';",
            class: "br4 click_active",
            onclick: move |_| book_click.call(book.clone()),
            div {
                style: "float: right",
                    myw::Button{border:"none", style:"width: 40px", onclick: move|_| up.call(index), myw::icon::Up {  }}
                myw::Button{border:"none", style:"width: 40px", onclick: move|_| down.call(index), myw::icon::Down {  }}
                myw::Button{border:"none", style:"width: 40px", onclick: move|_| remove.call(index), myw::icon::Close {  }}
            }
            p {class:"ellipsis",style:"font-size: 12px","行标：{book.line_index:} 字标：{book.font_index} "}
                // 总行数：{book.total_line}
                h3 { class:"ellipsis","{book.name}",}
            p {class:"ellipsis-2-lines","{book.path}"}
       }
    }
}
