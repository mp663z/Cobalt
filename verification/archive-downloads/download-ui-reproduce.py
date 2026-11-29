import importlib.util,json,os,pathlib,tempfile,subprocess,time
ROOT=pathlib.Path('/home/sandbox/cb/measure-basic')
spec=importlib.util.spec_from_file_location('runner',ROOT/'scripts/check-apps-sim.py');runner=importlib.util.module_from_spec(spec);spec.loader.exec_module(runner)
import argparse
p=argparse.ArgumentParser();p.add_argument('name');p.add_argument('url');args=p.parse_args()
out=pathlib.Path('/tmp/download-proof')/args.name;out.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(prefix='real-audit-') as tmp:
 tmp=pathlib.Path(tmp);seed=tmp/'seed/cobalt-sim-state/browser';seed.mkdir(parents=True);(seed/'browser-home').write_text(args.url);shelf=tmp/'seed/cobalt-sim-data/browser';shelf.mkdir(parents=True);(shelf/'download-alice-1234567890abcdef.epub').write_bytes(pathlib.Path('/tmp/archive-small.epub').read_bytes())
 route=tmp/'route.kobo';route.write_text('wait-for Search the web\ntap-id downloads\nwait-idle 30000\nshot-colour downloads-list\ntap-id download-file-0\nshot-colour selected-file\ntap-id download-open\nwait-idle 30000\nshot-colour reopened\ntap Back\ntap-id download-done\ntap-id samples\ntap-id browser-more\ntap-id go-home\nwait-idle 60000\ntap-id link-0\ntap-id download-start\ntap-id download-cancel\nwait-idle 30000\nshot-colour cancelled\n')
 env=dict(os.environ,KOBO_SIM_PROFILE='libra-colour-390',CARGO_TARGET_DIR=str(ROOT/'target'));env.pop('KOBO_SIM_OFFLINE',None)
 result=runner.run_app('browser',ROOT/'target/debug/kobo',out,env,300,route_override=route,seed_root=tmp/'seed');result.update(url=args.url,source_sha=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip());(out/'result.json').write_text(json.dumps(result,indent=2));print(json.dumps(result))
