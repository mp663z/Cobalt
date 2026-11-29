import pathlib,importlib.util,sys,tempfile,http.server,ssl,threading,os,json
R=pathlib.Path('/home/sandbox/cb/measure-basic');sys.path.insert(0,str(R/'scripts/quality'))
def load(p,n):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
runner=load(R/'scripts/check-apps-sim.py','runner');cert=load(R/'scripts/quality/check-audiobook-sim.py','cert')
class H(http.server.BaseHTTPRequestHandler):
 def log_message(self,*a):pass
 def do_GET(self):
  b=pathlib.Path('/tmp/archive-large.epub').read_bytes()
  if self.path=='/':
   b=b'<title>Large EPUB test</title><a href="/book.epub">Download test EPUB</a>';self.send_response(200)
  else:
   import re
   match=re.match(r'bytes=(\d+)-(\d+)',self.headers.get('Range',''))
   if match:
    start,end=map(int,match.groups());whole=len(b);b=b[start:end+1];self.send_response(206);self.send_header('Content-Range',f'bytes {start}-{min(end,whole-1)}/{whole}')
   else:self.send_response(200)
  self.send_header('Content-Length',str(len(b)));self.end_headers();self.wfile.write(b)

with tempfile.TemporaryDirectory() as t:
 t=pathlib.Path(t);host='optional-font.example.test';trust=cert.certificate(t,[host]);server=http.server.ThreadingHTTPServer(('127.0.0.1',0),H);tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER);tls.load_cert_chain(t/f'{host}.pem',t/f'{host}.key');server.socket=tls.wrap_socket(server.socket,server_side=True);threading.Thread(target=server.serve_forever,daemon=True).start()
 seed=t/'seed/cobalt-sim-state/browser';seed.mkdir(parents=True);(seed/'browser-home').write_text(f'https://{host}/')
 route=t/'route.kobo';route.write_text('wait-for Search the web\ntap-id samples\ntap-id browser-more\ntap-id go-home\nwait-idle 30000\ntap-id link-0\ntap-id download-start\nwait-idle 60000\nshot-colour saved-large\ntap-id download-open\nwait-idle 60000\nshot-colour reader-large\n')
 env=dict(os.environ,CARGO_TARGET_DIR=str(R/'target'),KOBO_SIM_PROFILE='libra-colour-390',KOBO_SIM_HTTP_FIXTURE=f'{host}=127.0.0.1:{server.server_port}',KOBO_SIM_TRUST_DIR=str(trust),KOBO_PAGE_CJK_FONT='/tmp/font-budget/CobaltCJKSubset.ttf')
 out=pathlib.Path('/tmp/archive-large-local-proof');out.mkdir(exist_ok=True);result=runner.run_app('browser',R/'target/debug/kobo',out,env,120,route_override=route,seed_root=t/'seed');(out/'result.json').write_text(json.dumps(result));print(result);server.shutdown()
