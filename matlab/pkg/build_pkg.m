function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage an Octave package outside the source tree using a built MEX file.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if exist(mex_file, 'file') ~= 3
        error('ricemath:package:mex', 'mex_file must name an existing MEX binary');
    end
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    out_dir = canonicalize_file_name(out_dir);
    if strcmp(out_dir, root) || strncmp(out_dir, [root filesep], numel(root) + 1)
        error('ricemath:package:output', 'out_dir must be outside the source tree');
    end
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    name = ['ricemath-finitemath-' strtrim(version{1})];
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    package = fullfile(stage, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_finitemath_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, listed] = system(['python3 -I ' shell_quote(generator) ' --list']);
    assert(status == 0, 'Cannot obtain the generated function inventory');
    index = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index >= 0, 'Cannot write package INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-finitemath >> Finite math through the C library\n');
    fprintf(index, 'Finance, matrices and Markov chains\n');
    for item = strsplit(strtrim(listed))
        fprintf(index, ' ricemath.finitemath.%s\n', item{1});
    end
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end

function quoted = shell_quote(value)
    % SHELL_QUOTE Protect a path passed to the package inventory command.
    quoted = ['''' strrep(value, '''', '''"''"''') ''''];
end
