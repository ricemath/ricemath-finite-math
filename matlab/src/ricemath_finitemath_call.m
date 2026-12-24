function [result, err] = ricemath_finitemath_call(outputs, name, varargin)
    % RICEMATH_FINITEMATH_CALL Validate real arrays and expand singleton dimensions.
    % Copyright (c) 2026 Kevin J. Rice
    vector_call = numel(varargin) == 1 && iscell(varargin{1});
    if vector_call
        varargin = varargin{1};
    end
    expand = ~vector_call && ~all(cellfun(@isscalar, varargin));
    shape = 0;
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            if isstruct(value) && ~vector_call
                [result, err] = measured_call(outputs, name, varargin);
                return
            end
            error('ricemath:finitemath:invalid_input', 'Inputs must be full real numeric arrays');
        end
        if ~isa(value, 'single')
            varargin{index} = double(value);
        end
        if ~expand
            continue
        end
        left = size(shape);
        right = size(value);
        left(end + 1:numel(right)) = 1;
        right(end + 1:numel(left)) = 1;
        if any(left ~= right & left ~= 1 & right ~= 1)
            error('ricemath:finitemath:invalid_input', 'Input shapes are incompatible');
        end
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    if ~expand
        [result, err] = invoke(outputs, name, varargin);
        return
    end
    for index = 1:numel(varargin)
        value = varargin{index};
        dims = max(ndims(shape), ndims(value));
        target = ones(1, dims);
        source = ones(1, dims);
        target(1:ndims(shape)) = size(shape);
        source(1:ndims(value)) = size(value);
        copies = target ./ max(source, 1);
        varargin{index} = repmat(value, copies);
    end
    [result, err] = invoke(outputs, name, varargin);
end

function [result, err] = invoke(outputs, name, args)
    % INVOKE Turn a returned C failure into the requested output form.
    [result, err] = ricemath_finitemath_mex(name, args{:});
    if isempty(err)
        return
    end
    err = describe(err);
    if outputs < 2
        error(['ricemath:finitemath:' err.kind_name], '%s', err.message);
    end
end

function err = describe(err)
    % DESCRIBE Add the message text of a returned C failure.
    switch err.kind_name
        case 'invalid_input'
            message = sprintf('invalid input %s: %s', err.field, err.reason);
        case 'invalid_std_dev'
            message = 'invalid input std_dev: std_dev must be finite and not negative';
        case 'length_mismatch'
            message = sprintf('slice %s has length %u, the dimensions need %u', ...
                              err.field, err.found, err.expected);
        case 'singular'
            message = 'the matrix is singular';
        otherwise
            message = sprintf('%s: %s', strrep(err.kind_name, '_', ' '), err.reason);
    end
    err.message = message;
end

function [result, err] = measured_call(outputs, name, args)
    % MEASURED_CALL Run a function with scalar measured inputs (struct with value and std_dev).
    count = numel(args);
    values = zeros(1, count);
    spread = zeros(1, count);
    flags = zeros(1, count);
    single_input = 0;
    for index = 1:count
        item = args{index};
        if isstruct(item)
            if numel(item) ~= 1
                error('ricemath:finitemath:invalid_input', ...
                      'invalid input %d: a struct array is not accepted, pass a scalar struct', ...
                      index);
            end
            if ~isequal(sort(fieldnames(item)), {'std_dev'; 'value'})
                error('ricemath:finitemath:invalid_input', ...
                      'invalid input %d: a measured input has only value and std_dev', index);
            end
            parts = {item.value, item.std_dev};
            flags(index) = 1;
        else
            parts = {item, 0};
        end
        for part = 1:2
            number = parts{part};
            if ~isnumeric(number) || ~isreal(number) || ~isscalar(number) || issparse(number)
                error('ricemath:finitemath:invalid_input', ...
                      'invalid input %d: a measured call needs real scalar numbers', index);
            end
            single_input = single_input || isa(number, 'single');
        end
        values(index) = double(parts{1});
        spread(index) = double(parts{2});
    end
    mode = double(single_input);
    [result, err] = ricemath_finitemath_mex(['measured:' name], values, spread, flags, mode);
    if isempty(err)
        return
    end
    if err.status - 256 * floor(err.status / 256) == 16
        err.kind_name = 'invalid_std_dev';
    end
    err = describe(err);
    if outputs < 2
        error(['ricemath:finitemath:' err.kind_name], '%s', err.message);
    end
end
