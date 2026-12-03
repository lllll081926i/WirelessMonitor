"""纯只读探测：对每个 260D 集合尝试 GetFeature(0x08)，不做任何 SetFeature。"""
import hid, sys

paths = [d for d in hid.enumerate() if d.get('vendor_id') == 0x260D]
print('hidapi path type:', type(paths[0]['path']).__name__)
for d in paths:
    p = d['path']
    if isinstance(p, bytes):
        p = p.decode('utf-8', 'replace')
    label = 'if%d up=%04X u=%d %s' % (d['interface_number'], d['usage_page'], d['usage'],
                                      p.split('#')[-1][:8])
    dev = hid.device()
    try:
        dev.open_path(d['path'])
    except Exception as e:
        print('OPENFAIL', label, e)
        continue
    for rid, ln in ((0x08, 17), (0x08, 0x21), (0x00, 17)):
        try:
            if ln == 0x21:
                got = dev.get_feature_report(rid, 0x21)
            else:
                got = dev.get_feature_report(rid, ln)
            print('%-40s rid=%#04x len=%d -> %s' % (label, rid, ln,
                  bytes(got).hex(' ') if got else '<empty>'))
        except Exception as e:
            print('%-40s rid=%#04x len=%d -> ERR %s' % (label, rid, ln, e))
    dev.close()
