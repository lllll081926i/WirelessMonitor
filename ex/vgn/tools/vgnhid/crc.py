"""校验算法集合（全部来自客户端真实实现，勿改）。"""

def crc_mouse(prefix, report_id=8):
    """鼠标 Flash 协议 (ea/) 的末字节校验。
    客户端: getCrc(e){t=sum(e[0..len-2])&255; return 85-t} 然后 e[15]=(crc - reportId)&255
    """
    s = sum(prefix) & 0xFF
    return (85 - s) & 0xFF


def crc_mouse_tail(prefix, report_id=8):
    """返回应写入 e[15] 的值。"""
    return (crc_mouse(prefix, report_id) - report_id) & 0xFF


def crc_qmark(data):
    """255 - sum(data) & 255 —— 用于 Ql/hc/jc/Jd 系列（键盘）。data 含末尾校验位(0)。"""
    return (255 - (sum(data) & 0xFF)) & 0xFF


def crc_td(payload):
    """Td(yjxkeyboard): sum(payload[3:]) & 255，写入 payload[2]。"""
    return sum(payload[3:]) & 0xFF


def crc_mn(frame):
    """mn(arbit Flash68): sum(frame[4:64]) & 255，写入 frame[3]。"""
    return sum(frame[4:64]) & 0xFF
