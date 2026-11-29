import pathlib,importlib.util,sys,tempfile,http.server,ssl,threading,os,json
R=pathlib.Path('/home/sandbox/cb/measure-basic');sys.path.insert(0,str(R/'scripts/quality'))
def load(p,n):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
runner=load(R/'scripts/check-apps-sim.py','runner');cert=load(R/'scripts/quality/check-audiobook-sim.py','cert')
class H(http.server.BaseHTTPRequestHandler):
 def log_message(self,*a):pass
 def do_GET(self):
  b='<title>Optional CJK</title><h1>日本語 中文</h1><p>日本語の本 中国人民 一二三四五六七八九十</p><p>Headphones 🎧 Latin remains readable.</p>'.encode();self.send_response(200);self.send_header('Content-Type','text/html; charset=utf-8');self.send_header('Content-Length',str(len(b)));self.end_headers();self.wfile.write(b)
with tempfile.TemporaryDirectory() as t:
 t=pathlib.Path(t);host='optional-font.example.test';trust=cert.certificate(t,[host]);server=http.server.ThreadingHTTPServer(('127.0.0.1',0),H);tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER);tls.load_cert_chain(t/f'{host}.pem',t/f'{host}.key');server.socket=tls.wrap_socket(server.socket,server_side=True);threading.Thread(target=server.serve_forever,daemon=True).start()
 seed=t/'seed/cobalt-sim-state/browser';seed.mkdir(parents=True);(seed.parent.parent/'cobalt-sim-data/browser').mkdir(parents=True);(seed.parent.parent/'cobalt-sim-data/browser/cjk.ttf').write_bytes(pathlib.Path('/tmp/font-budget/CobaltCJKSubset.ttf').read_bytes());(seed/'browser-home').write_text(f'https://{host}/')
 route=t/'route.kobo';route.write_text('wait-for Search the web\ntap-id samples\ntap-id browser-more\ntap-id go-home\nwait-idle 30000\ntap-id browser-more\ntap-id navigate\ntap-id page-view\nwait-idle 30000\nshot-colour optional-cjk\n')
 env=dict(os.environ,CARGO_TARGET_DIR=str(R/'target'),KOBO_SIM_PROFILE='libra-colour-390',KOBO_SIM_HTTP_FIXTURE=f'{host}=127.0.0.1:{server.server_port}',KOBO_SIM_TRUST_DIR=str(trust),KOBO_PAGE_CJK_FONT='/nonexistent/direct-font-disabled.ttf')
 out=pathlib.Path('/tmp/optional-cjk-shelf-app');out.mkdir(exist_ok=True);result=runner.run_app('browser',R/'target/debug/kobo',out,env,120,route_override=route,seed_root=t/'seed');(out/'result.json').write_text(json.dumps(result));print(result);server.shutdown()
