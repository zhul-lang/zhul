/* 本仓库自写的 **BSD `sys/queue.h` 子集**（freestanding 声明头，见 stdio.h 的说明）。
 *
 * 为什么需要：esp-idf 的 `esp_wifi/include/esp_private/esp_wifi_types_private.h:20` 会
 * `#include "sys/queue.h"`（那个头实际**没用**里面的宏，但 include 是真存在的），
 * 而 `sys/queue.h` 属于 newlib 的 libc 头 —— 本链不带 newlib 的头（见 vendor/idf/SOURCE）。
 *
 * 提供的是 BSD 4 组侵入式链表的**标准宏**：`SLIST`（单链）、`STAILQ`（尾指针单链）、
 * `LIST`（双链）、`TAILQ`（带尾指针双链）。语义与 FreeBSD/NetBSD 的 `sys/queue.h` 相同
 * （这几组宏是公开的经典实现，字段名与操作名都照原样，便于使用者对照）。
 *
 * **未提供**（用到就编译期报错，绝不静默给一个行为不同的替身）：
 * `CIRCLEQ_*`、`*_FOREACH_FROM`、`*_CONCAT`、`TRACEBUF` 相关。
 */
#ifndef _ZL_SYS_QUEUE_H
#define _ZL_SYS_QUEUE_H

#include <stddef.h>

#define ZL_Q_CAST(ptr, type) ((type *)(void *)(ptr))

/* ── SLIST：单链，头里只有首元素 ── */
#define SLIST_HEAD(name, type)                       \
    struct name {                                    \
        struct type *slh_first;                      \
    }

#define SLIST_HEAD_INITIALIZER(head) { NULL }

#define SLIST_ENTRY(type)      \
    struct {                   \
        struct type *sle_next; \
    }

#define SLIST_FIRST(head) ((head)->slh_first)
#define SLIST_END(head) NULL
#define SLIST_EMPTY(head) (SLIST_FIRST(head) == SLIST_END(head))
#define SLIST_NEXT(elm, field) ((elm)->field.sle_next)

#define SLIST_INIT(head)              \
    do {                              \
        SLIST_FIRST(head) = NULL;     \
    } while (0)

#define SLIST_INSERT_HEAD(head, elm, field)         \
    do {                                            \
        SLIST_NEXT((elm), field) = SLIST_FIRST(head); \
        SLIST_FIRST(head) = (elm);                  \
    } while (0)

#define SLIST_INSERT_AFTER(slistelm, elm, field)                     \
    do {                                                             \
        SLIST_NEXT((elm), field) = SLIST_NEXT((slistelm), field);     \
        SLIST_NEXT((slistelm), field) = (elm);                        \
    } while (0)

#define SLIST_REMOVE_HEAD(head, field)                       \
    do {                                                     \
        SLIST_FIRST(head) = SLIST_NEXT(SLIST_FIRST(head), field); \
    } while (0)

#define SLIST_REMOVE(head, elm, type, field)                          \
    do {                                                              \
        if (SLIST_FIRST(head) == (elm)) {                             \
            SLIST_REMOVE_HEAD(head, field);                           \
        } else {                                                      \
            struct type *zl_curelm = SLIST_FIRST(head);               \
            while (SLIST_NEXT(zl_curelm, field) != (elm)) {           \
                zl_curelm = SLIST_NEXT(zl_curelm, field);             \
            }                                                         \
            SLIST_NEXT(zl_curelm, field) = SLIST_NEXT((elm), field);  \
        }                                                             \
    } while (0)

#define SLIST_FOREACH(var, head, field) \
    for ((var) = SLIST_FIRST(head); (var); (var) = SLIST_NEXT(var, field))

/* ── STAILQ：单链 + 尾指针 ── */
#define STAILQ_HEAD(name, type)                      \
    struct name {                                    \
        struct type *stqh_first;                     \
        struct type **stqh_last;                     \
    }

#define STAILQ_HEAD_INITIALIZER(head) { NULL, &(head).stqh_first }

#define STAILQ_ENTRY(type)       \
    struct {                     \
        struct type *stqe_next;  \
    }

#define STAILQ_FIRST(head) ((head)->stqh_first)
#define STAILQ_END(head) NULL
#define STAILQ_EMPTY(head) (STAILQ_FIRST(head) == STAILQ_END(head))
#define STAILQ_NEXT(elm, field) ((elm)->field.stqe_next)

#define STAILQ_INIT(head)                                \
    do {                                                 \
        (head)->stqh_first = NULL;                       \
        (head)->stqh_last = &(head)->stqh_first;          \
    } while (0)

#define STAILQ_INSERT_HEAD(head, elm, field)                        \
    do {                                                            \
        if (((elm)->field.stqe_next = (head)->stqh_first) == NULL) { \
            (head)->stqh_last = &(elm)->field.stqe_next;            \
        }                                                           \
        (head)->stqh_first = (elm);                                 \
    } while (0)

#define STAILQ_INSERT_TAIL(head, elm, field)            \
    do {                                                \
        (elm)->field.stqe_next = NULL;                  \
        *(head)->stqh_last = (elm);                     \
        (head)->stqh_last = &(elm)->field.stqe_next;    \
    } while (0)

#define STAILQ_REMOVE_HEAD(head, field)                                     \
    do {                                                                    \
        if (((head)->stqh_first = (head)->stqh_first->field.stqe_next) == NULL) { \
            (head)->stqh_last = &(head)->stqh_first;                        \
        }                                                                   \
    } while (0)

#define STAILQ_FOREACH(var, head, field) \
    for ((var) = STAILQ_FIRST(head); (var); (var) = STAILQ_NEXT(var, field))

/* ── LIST：双链（头里只有首元素） ── */
#define LIST_HEAD(name, type)                       \
    struct name {                                   \
        struct type *lh_first;                      \
    }

#define LIST_HEAD_INITIALIZER(head) { NULL }

#define LIST_ENTRY(type)                            \
    struct {                                        \
        struct type *le_next;                       \
        struct type **le_prev;                      \
    }

#define LIST_FIRST(head) ((head)->lh_first)
#define LIST_END(head) NULL
#define LIST_EMPTY(head) (LIST_FIRST(head) == LIST_END(head))
#define LIST_NEXT(elm, field) ((elm)->field.le_next)

#define LIST_INIT(head)                  \
    do {                                 \
        LIST_FIRST(head) = NULL;         \
    } while (0)

#define LIST_INSERT_HEAD(head, elm, field)                          \
    do {                                                            \
        if (((elm)->field.le_next = (head)->lh_first) != NULL) {    \
            (head)->lh_first->field.le_prev = &(elm)->field.le_next; \
        }                                                           \
        (head)->lh_first = (elm);                                   \
        (elm)->field.le_prev = &(head)->lh_first;                   \
    } while (0)

#define LIST_REMOVE(elm, field)                                         \
    do {                                                                \
        if ((elm)->field.le_next != NULL) {                             \
            (elm)->field.le_next->field.le_prev = (elm)->field.le_prev;  \
        }                                                               \
        *(elm)->field.le_prev = (elm)->field.le_next;                    \
    } while (0)

#define LIST_FOREACH(var, head, field) \
    for ((var) = LIST_FIRST(head); (var); (var) = LIST_NEXT(var, field))

/* ── TAILQ：双链 + 尾指针 ── */
#define TAILQ_HEAD(name, type)                       \
    struct name {                                    \
        struct type *tqh_first;                      \
        struct type **tqh_last;                      \
    }

#define TAILQ_HEAD_INITIALIZER(head) { NULL, &(head).tqh_first }

#define TAILQ_ENTRY(type)                            \
    struct {                                         \
        struct type *tqe_next;                       \
        struct type **tqe_prev;                      \
    }

#define TAILQ_FIRST(head) ((head)->tqh_first)
#define TAILQ_END(head) NULL
#define TAILQ_EMPTY(head) (TAILQ_FIRST(head) == TAILQ_END(head))
#define TAILQ_NEXT(elm, field) ((elm)->field.tqe_next)
#define TAILQ_LAST(head, headname) (*(((struct headname *)((head)->tqh_last))->tqh_last))

#define TAILQ_INIT(head)                          \
    do {                                          \
        (head)->tqh_first = NULL;                 \
        (head)->tqh_last = &(head)->tqh_first;    \
    } while (0)

#define TAILQ_INSERT_HEAD(head, elm, field)                         \
    do {                                                            \
        if (((elm)->field.tqe_next = (head)->tqh_first) != NULL) {  \
            (head)->tqh_first->field.tqe_prev = &(elm)->field.tqe_next; \
        } else {                                                    \
            (head)->tqh_last = &(elm)->field.tqe_next;              \
        }                                                           \
        (head)->tqh_first = (elm);                                  \
        (elm)->field.tqe_prev = &(head)->tqh_first;                 \
    } while (0)

#define TAILQ_INSERT_TAIL(head, elm, field)              \
    do {                                                 \
        (elm)->field.tqe_next = NULL;                    \
        (elm)->field.tqe_prev = (head)->tqh_last;        \
        *(head)->tqh_last = (elm);                       \
        (head)->tqh_last = &(elm)->field.tqe_next;       \
    } while (0)

#define TAILQ_REMOVE(head, elm, field)                                  \
    do {                                                                \
        if (((elm)->field.tqe_next) != NULL) {                           \
            (elm)->field.tqe_next->field.tqe_prev = (elm)->field.tqe_prev; \
        } else {                                                        \
            (head)->tqh_last = (elm)->field.tqe_prev;                    \
        }                                                               \
        *(elm)->field.tqe_prev = (elm)->field.tqe_next;                  \
    } while (0)

#define TAILQ_FOREACH(var, head, field) \
    for ((var) = TAILQ_FIRST(head); (var); (var) = TAILQ_NEXT(var, field))

#endif /* _ZL_SYS_QUEUE_H */
