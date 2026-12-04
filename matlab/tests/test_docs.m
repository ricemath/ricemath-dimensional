function test_docs(document)
    % TEST_DOCS Keep the displayed script, output and complete API table checked.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        document = fileread('docs/matlab.md');
    end
    script = fileread('matlab/examples/example.m');
    code = regexp(document, '```matlab\n([\s\S]*?)```', 'tokens');
    assert(any(cellfun(@(block) strcmp(block{1}, script), code)), ...
           'Document MATLAB block differs from matlab/examples/example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    block = regexp(document, [marker '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(block), 'Missing expected output block');
    actual = evalc('run(''matlab/examples/example.m'')');
    expected_lines = strsplit(block{1}, '\n');
    actual_lines = strsplit(actual, '\n');
    assert(numel(actual_lines), numel(expected_lines), 'Example output line count differs');
    for line = 1:numel(expected_lines)
        assert(strcmp(actual_lines{line}, expected_lines{line}), ...
               sprintf('Example output line %d differs: expected <%s>, got <%s>', ...
                       line, expected_lines{line}, actual_lines{line}));
    end
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    for name = strsplit(strtrim(names))
        assert(~isempty(strfind(document, ['`ricemath.dimensional.' name{1} '('])), ...
               ['Missing documented function: ' name{1}]);
    end
end

%!test
%! % Given the document, when the example runs, then code and every output line match.
%! test_docs();

%!test
%! % Given a changed output line, when checked, then the failure identifies that line.
%! document = fileread('docs/matlab.md');
%! document = strrep(document, 'Re: 12', 'Re: changed');
%! fail('test_docs(document)', 'Example output line 1 differs');
