import hid
for d in hid.enumerate(0x260D, None if False else 0):
    pass
devs = [d for d in hid.enumerate() if d.get('vendor_id') == 0x260D]
for d in devs:
    print('---')
    for k in ('path','product_string','manufacturer_string','serial_number','interface_number','usage_page','usage','release_number','product_id'):
        v = d.get(k)
        if isinstance(v, bytes):
            try: v = v.decode('utf-8', 'replace')
            except Exception: v = repr(v)
        print(' %-18s %s' % (k, v))
