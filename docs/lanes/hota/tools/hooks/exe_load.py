import importlib.util, sys, pickle
spec=importlib.util.spec_from_file_location('exe',str(__import__('paths').ROOT/'scripts'/'exe.py'))
exe=importlib.util.module_from_spec(spec); sys.modules['exe']=exe; spec.loader.exec_module(exe)
def load():
    return exe.setup()
