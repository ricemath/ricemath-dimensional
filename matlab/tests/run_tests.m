function failures = run_tests()
    % RUN_TESTS Run every Octave test block and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        path = fullfile(files(index).folder, files(index).name);
        [passed, total] = test(path, 'quiet');
        if passed < total
            printf('FAILED: %s passed %d of %d tests\n', path, passed, total);
            test(path, 'verbose');
        end
        failures = failures + total - passed;
    end
end
